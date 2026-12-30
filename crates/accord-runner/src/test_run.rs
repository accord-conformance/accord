use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use accord_core::Status;
use accord_phpt::{Expectation, Sapi, Test, normalize, trim};
use regex::bytes::{Captures, Regex};

use crate::exec::{self, Capture, Output};
use crate::ini::Ini;
use crate::request;
use crate::sandbox::Sandbox;
use crate::{Engine, Options};

const MAX_DIFF: usize = 8 << 10;

/// Memory that one process may allocate, in KiB. `sapi/cli/tests/upload_2G.phpt` needs over 2 GiB.
/// Other tests ask for as much as they can get, and an engine without a working `memory_limit`
/// would use up the machine. A heavy test runs alone and gets what is free, except for `RESERVE`.
pub const MAX_MEMORY: u64 = 3 << 20;
const RESERVE: u64 = 1 << 20;

const SIGTERM: i32 = 15;

/// Variables that SKIPIF and CLEAN must not see (lines 2338-2343 and 2764-2769).
const REQUEST_VARIABLES: [&str; 4] =
    ["REQUEST_METHOD", "QUERY_STRING", "PATH_TRANSLATED", "SCRIPT_FILENAME"];

pub type Env = BTreeMap<OsString, OsString>;

/// What one run of a test produced. `Outcome` adds the test's ID and verdict.
#[derive(Debug)]
pub struct Report {
    pub status: Status,
    pub duration: Duration,
    pub note: Option<String>,
    pub exit_code: Option<i32>,
}

impl Report {
    pub fn without_run(status: Status, note: impl Into<String>) -> Self {
        Self { status, duration: Duration::ZERO, note: Some(note.into()), exit_code: None }
    }
}

/// What a test gets besides its own sections.
#[derive(Clone, Debug, Default)]
pub struct Extra {
    pub env: BTreeMap<String, String>,
    /// Empty files next to the test. They tell it that a server runs.
    pub files: Vec<String>,
    /// Extensions that the REDIRECTTEST asks for that runs this test.
    pub extensions: Vec<String>,
    /// The path of that REDIRECTTEST.
    pub redirect: Option<PathBuf>,
}

/// Runs a test like `run_test` (lines 2006-3099). `Err` means that the harness failed.
/// The flag says whether a failure is worth one retry (lines 2895-2898).
pub fn run(
    engine: &Engine,
    options: &Options,
    test: &Test,
    name: &OsStr,
    sandbox: &Sandbox,
    extra: &Extra,
) -> Result<(Report, bool), String> {
    let missing = |note| Ok((Report::without_run(Status::MissingCapability, note), false));
    let sapi = test.sapi();
    let (program, name_of_program) = match sapi {
        Sapi::Cli => (Some(&engine.binary), "cli"),
        Sapi::Cgi => (engine.cgi.as_ref(), "cgi"),
        Sapi::Phpdbg => (engine.phpdbg.as_ref(), "phpdbg"),
    };
    let Some(program) = program else { return missing(format!("missing SAPI: {name_of_program}")) };
    let base_ini = match extensions(engine, test, extra) {
        Ok(ini) => ini,
        Err(note) => return missing(note),
    };
    let expected = test.expectation().ok_or("the test expects nothing")?;
    let max_memory = if test.is_heavy() { free_memory() } else { MAX_MEMORY };
    let run = Run { engine, options, sandbox, name, extra, sapi, program, base_ini, max_memory };
    for file in &extra.files {
        sandbox.write(&sandbox.dir.join(file), b"").map_err(|e| format!("{file}: {e}"))?;
    }
    run.test(test, &expected)
}

/// What a heavy test may allocate, in KiB.
fn free_memory() -> u64 {
    let text = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let line = text.lines().find_map(|line| line.strip_prefix("MemAvailable:"));
    let free = line.and_then(|line| line.split_whitespace().next()?.parse::<u64>().ok());
    free.unwrap_or_default().saturating_sub(RESERVE).max(MAX_MEMORY)
}

/// The settings that load what the test needs. The error says what is missing.
pub fn extensions(engine: &Engine, test: &Test, extra: &Extra) -> Result<Ini, String> {
    let (mut settings, mut missing) = (Vec::new(), Vec::new());
    for name in test.extensions().into_iter().chain(extra.extensions.iter().cloned()) {
        if engine.extensions.contains(&name) {
            continue;
        }
        // Lines 2257-2276.
        let file = engine.extension_dir.as_ref().map(|dir| dir.join(format!("{name}.so")));
        match file.filter(|file| file.is_file()) {
            Some(file) => settings.push(format!("extension={}\n", file.display())),
            None => missing.push(name),
        }
    }
    if !missing.is_empty() {
        return Err(format!("missing extensions: {}", missing.join(", ")));
    }
    Ok(Ini::with(&settings.concat()))
}

pub struct Run<'a> {
    pub engine: &'a Engine,
    pub options: &'a Options,
    pub sandbox: &'a Sandbox,
    pub name: &'a OsStr,
    pub extra: &'a Extra,
    pub sapi: Sapi,
    /// The engine's program for `sapi`.
    pub program: &'a Path,
    pub base_ini: Ini,
    /// In KiB.
    pub max_memory: u64,
}

impl Run<'_> {
    fn test(&self, test: &Test, expected: &Expectation) -> Result<(Report, bool), String> {
        let done = |status, note: &str| Ok((Report::without_run(status, note), false));
        let file = self.file("php");
        let mut env = self.environment(test);
        let mut ini = self.base_ini.clone();
        if let Some(text) = test.get("INI") {
            match self.expand_ini(text, &env) {
                Ok(text) => ini.merge(&text),
                Err(variable) => {
                    return done(
                        Status::Skip,
                        &format!("Environment variable {variable} is not set"),
                    );
                }
            }
        }
        let args = self.engine.args.iter().map(|a| shell_quote(a)).collect::<Vec<_>>().join(" ");
        let extra = [args.as_bytes(), b" ", &ini.shell_arguments(&self.engine.ini_flag)].concat();
        set(&mut env, "TEST_PHP_EXTRA_ARGS", OsString::from_vec(extra));

        let mut expected_failure = test.has("XFAIL");
        if let Some(code) = test.non_empty("SKIPIF") {
            match self.skip_if(code, &env)? {
                SkipIf::Run => {}
                SkipIf::ExpectFailure => expected_failure = true,
                SkipIf::Skip(reason) => return done(Status::Skip, &reason),
                SkipIf::Invalid(output) => {
                    let note = format!("invalid output from SKIPIF: {output}");
                    return done(Status::HarnessError, &truncate(note));
                }
            }
        }

        // Lines 2516-2539 and 2648-2652.
        let file = match test.get("FILE") {
            Some(code) => {
                self.sandbox.write(&file, code).map_err(|e| e.to_string())?;
                file
            }
            None => PathBuf::new(),
        };
        set(&mut env, "REDIRECT_STATUS", "1");
        let body = match request::prepare(test, &mut env) {
            Ok(body) => body,
            Err(error) => return done(Status::HarnessError, &error),
        };
        for name in ["PATH_TRANSLATED", "SCRIPT_FILENAME"] {
            env.entry(name.into()).or_insert_with(|| file.clone().into());
        }
        if test.has("XLEAK") {
            set(&mut env, "ZEND_ALLOC_PRINT_LEAKS", "0");
        }

        env.retain(|_, value| !value.is_empty());

        // Lines 2098 and 2109.
        let mut arguments: Vec<OsString> = match self.sapi {
            Sapi::Cli => vec![],
            Sapi::Cgi => vec!["-C".into()],
            Sapi::Phpdbg => vec!["-qIb".into()],
        };
        arguments.extend(self.arguments(&ini));
        arguments.extend(["-f".into(), file.into()]);
        let mut command = self.command(self.program, test.get("ARGS"));
        command.args(arguments);
        let input = body.as_deref().or(test.get("STDIN")).unwrap_or_default();
        let mut streams = capture(test);
        streams.stdin |= body.is_some();
        let output = self.execute(&mut command, &env, input, streams)?;

        let clean = match test.non_empty("CLEAN") {
            Some(code) => self.helper("clean.php", trim(code), &env, false)?,
            None => Vec::new(),
        };

        // A signal is part of the output, so a test can expect it (lines 1402-1405).
        let mut data = output.data.clone();
        if let Some(signal) = output.signal() {
            data.extend_from_slice(format!("\nTermsig={signal}\n").as_bytes());
        }
        let (headers, data) = match self.sapi {
            Sapi::Cgi => request::split_response(&data),
            _ => (Vec::new(), data.as_slice()),
        };
        let actual = normalize(data);
        let (headers_pass, wanted, found) =
            request::check_headers(test.get("EXPECTHEADERS").unwrap_or_default(), &headers);
        let mut report = Report {
            status: Status::Pass,
            duration: output.duration,
            note: None,
            exit_code: output.code(),
        };
        let body_passes = match expected.matches(&actual) {
            Ok(matches) => matches && output.status.is_some(),
            Err(error) => {
                report.status = Status::HarnessError;
                report.note = Some(error);
                return Ok((report, false));
            }
        };
        if body_passes && headers_pass {
            if !matches!(clean.as_slice(), b"" | b"0") {
                report.status = Status::HarnessError;
                let clean = String::from_utf8_lossy(&clean);
                report.note = Some(truncate(format!("invalid output from CLEAN: {clean}")));
            } else if expected_failure {
                report.status = Status::Xpass;
            }
            return Ok((report, false));
        }
        let actual = self.hide_paths(&actual);
        let mut note = String::new();
        if !headers_pass {
            note = text_diff(&wanted, &self.hide_paths(&found));
        }
        if !body_passes {
            note += &diff(expected, &actual);
        }
        report.note = Some(truncate(note));
        report.status = if expected_failure {
            Status::Xfail
        } else if output.status.is_none() {
            Status::Timeout
        } else if output.signal().is_some() {
            Status::Crash
        } else {
            Status::Fail
        };
        // A test that runs at the same time may send SIGTERM to every process it can reach.
        let ended = output.signal() == Some(SIGTERM);
        let retry = !body_passes && (test.is_flaky() || is_flaky_output(&actual));
        Ok((report, ended || retry))
    }

    pub fn skip_if(&self, code: &[u8], env: &Env) -> Result<SkipIf, String> {
        Ok(skip_result(&self.helper("skip.php", code, env, true)?))
    }

    /// `<test>.php`, `<test>.skip.php` or `<test>.clean.php` next to the test.
    fn file(&self, extension: &str) -> PathBuf {
        self.sandbox.dir.join(self.name).with_extension(extension)
    }

    fn arguments(&self, ini: &Ini) -> Vec<OsString> {
        let mut arguments: Vec<OsString> = self.engine.args.iter().map(Into::into).collect();
        arguments.extend(ini.arguments(&self.engine.ini_flag));
        arguments
    }

    /// The engine, started by a shell that limits its memory and splits the raw text of ARGS, as in
    /// lines 2669-2673.
    fn command(&self, program: &Path, args: Option<&[u8]>) -> Command {
        let mut script = format!("ulimit -d {}; exec \"$@\"", self.max_memory).into_bytes();
        if let Some(args) = args {
            script.extend_from_slice(b" -- ");
            script.extend_from_slice(args);
        }
        let mut command = Command::new("/bin/sh");
        command.arg("-c").arg(OsString::from_vec(script)).arg("sh").arg(program);
        command
    }

    /// The same small environment on every machine (SPEC §7), then what the run adds, then ENV
    /// (lines 2201-2220).
    pub fn environment(&self, test: &Test) -> Env {
        let mut env = Env::new();
        let path =
            std::env::var_os("PATH").unwrap_or_else(|| "/usr/local/bin:/usr/bin:/bin".into());
        set(&mut env, "PATH", path);
        set(&mut env, "TZ", "UTC");
        set(&mut env, "LC_ALL", "C");
        for name in ["HOME", "TMPDIR", "TEMP"] {
            set(&mut env, name, &self.sandbox.tmp);
        }
        for name in ["NO_INTERACTION", "SKIP_ONLINE_TESTS", "SKIP_IO_CAPTURE_TESTS"] {
            set(&mut env, name, "1");
        }
        set(&mut env, "TEST_PHP_SRCDIR", &self.sandbox.root);
        // Lets tests share the results of slow probes; here, only the processes of one test.
        set(&mut env, "TEST_PHP_SHARED_CACHE_DIR", self.sandbox.cache());
        // Lines 684-698.
        for (name, program) in [
            ("TEST_PHP_EXECUTABLE", Some(&self.engine.binary)),
            ("TEST_PHP_CGI_EXECUTABLE", self.engine.cgi.as_ref()),
            ("TEST_PHPDBG_EXECUTABLE", self.engine.phpdbg.as_ref()),
        ] {
            if let Some(program) = program {
                set(&mut env, name, program);
                let escaped = shell_quote(&program.to_string_lossy());
                set(&mut env, format!("{name}_ESCAPED"), escaped);
            }
        }
        for (name, value) in &self.extra.env {
            let value = replace(value.as_bytes(), "{PWD}", &self.sandbox.dir);
            let value = replace(&value, "{ROOT}", &self.sandbox.root);
            set(&mut env, name, OsString::from_vec(value));
        }

        let text = replace(test.get("ENV").unwrap_or_default(), "{PWD}", &self.sandbox.dir);
        for line in text.split(|b| *b == b'\n').map(trim) {
            if let Some(at) = line.iter().position(|b| *b == b'=').filter(|at| *at > 0) {
                set(&mut env, OsStr::from_bytes(&line[..at]), OsStr::from_bytes(&line[at + 1..]));
            }
        }
        // PHP does not pass empty variables on.
        env.retain(|_, value| !value.is_empty());
        env
    }

    /// Lines 2295-2311. The error is the name of a variable that is not set.
    fn expand_ini(&self, text: &[u8], env: &Env) -> Result<Vec<u8>, String> {
        let text = replace(text, "{PWD}", &self.sandbox.dir);
        let text = replace(&text, "{TMP}", &self.sandbox.tmp);
        let mail = Regex::new(r"(?-u)\{MAIL:(\S+)\}").expect("valid pattern");
        let text = mail.replace_all(&text, &b"tee $1 >/dev/null"[..]);
        let variable = Regex::new(r"(?-u)\{ENV:(\S+)\}").expect("valid pattern");
        let value = |c: &Captures| {
            let name = OsStr::from_bytes(&c[1]);
            env.get(name).cloned().or_else(|| std::env::var_os(name)).map(OsString::into_vec)
        };
        if let Some(unset) = variable.captures_iter(&text).find(|c| value(c).is_none()) {
            return Err(String::from_utf8_lossy(&unset[1]).into_owned());
        }
        Ok(variable.replace_all(&text, |c: &Captures| value(c).unwrap_or_default()).into_owned())
    }

    /// Runs SKIPIF or CLEAN and returns its trimmed standard output (lines 2334-2370 and
    /// 2745-2772).
    pub fn helper(
        &self,
        extension: &str,
        code: &[u8],
        env: &Env,
        skip: bool,
    ) -> Result<Vec<u8>, String> {
        let file = self.file(extension);
        self.sandbox.write(&file, code).map_err(|e| e.to_string())?;
        let mut ini = self.base_ini.clone();
        ini.merge(b"opcache.file_cache=\nopcache.file_cache_only=0");
        let mut env = env.clone();
        for name in REQUEST_VARIABLES {
            env.remove(OsStr::new(name));
        }
        if skip {
            ini.merge(b"display_errors=1\ndisplay_startup_errors=0");
            set(&mut env, "TEST_PHP_EVALUATING_SKIPIF", "1");
        }
        let mut command = match self.sapi {
            // SKIPIF runs on the program of the test.
            Sapi::Cgi if skip => {
                let mut command = self.command(self.program, None);
                command.args(["-C", "-q"]).args(self.arguments(&ini));
                command
            }
            Sapi::Phpdbg if skip => {
                let mut command = self.command(self.program, None);
                command.args(["-qIb", "-rr", "-q"]).args(self.arguments(&ini));
                command
            }
            _ => {
                let mut command = self.command(&self.engine.binary, None);
                command.args(self.arguments(&ini)).arg("-f");
                command
            }
        };
        command.arg(&file);
        let capture = Capture { stdin: true, stdout: true, stderr: false };
        let output = self.execute(&mut command, &env, b"", capture)?;
        fs::remove_file(&file)
            .or_else(|e| if file.exists() { Err(e.to_string()) } else { Ok(()) })?;
        let mut data = output.data.clone();
        if let Some(signal) = output.signal() {
            data.extend_from_slice(format!("\nTermsig={signal}\n").as_bytes());
        } else if output.status.is_none() {
            data.extend_from_slice(b"\n ** ERROR: process timed out **\n");
        }
        Ok(self.hide_paths(trim(&data)))
    }

    /// Temporary paths differ in every run, and results should not.
    fn hide_paths(&self, output: &[u8]) -> Vec<u8> {
        let output = replace(output, &self.sandbox.tmp.to_string_lossy(), Path::new("{TMP}"));
        let output = replace(&output, &self.sandbox.root.to_string_lossy(), Path::new("{ROOT}"));
        replace(&output, &self.sandbox.shared.to_string_lossy(), Path::new("{ROOT}"))
    }

    fn execute(
        &self,
        command: &mut Command,
        env: &Env,
        input: &[u8],
        capture: Capture,
    ) -> Result<Output, String> {
        command.env_clear().envs(env).current_dir(&self.sandbox.root);
        if let Some(user) = self.options.user {
            command.uid(user.id).gid(user.group);
        }
        exec::run(command, input, capture, self.options.timeout)
            .map_err(|e| format!("cannot run {}: {e}", self.engine.binary.display()))
    }
}

pub fn set(env: &mut Env, name: impl AsRef<OsStr>, value: impl AsRef<OsStr>) {
    env.insert(name.as_ref().to_owned(), value.as_ref().to_owned());
}

fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

fn replace(text: &[u8], from: &str, to: &Path) -> Vec<u8> {
    let pattern = Regex::new(&regex::escape(from)).expect("escaped");
    pattern.replace_all(text, regex::bytes::NoExpand(to.as_os_str().as_bytes())).into_owned()
}

fn capture(test: &Test) -> Capture {
    let Some(text) = test.get("CAPTURE_STDIO") else {
        return Capture { stdin: true, stdout: true, stderr: true };
    };
    let text = String::from_utf8_lossy(text).to_uppercase();
    let has = |name| text.contains(name);
    Capture { stdin: has("STDIN"), stdout: has("STDOUT"), stderr: has("STDERR") }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SkipIf {
    Run,
    Skip(String),
    ExpectFailure,
    /// The output.
    Invalid(String),
}

/// Lines 2389-2427, and 3908 for `nocache`.
fn skip_result(output: &[u8]) -> SkipIf {
    let text = String::from_utf8_lossy(output);
    let starts = |word: &str| text.get(..word.len()).is_some_and(|t| t.eq_ignore_ascii_case(word));
    let rest = |word: &str| text[word.len()..].lines().next().unwrap_or_default().to_owned();
    if text.is_empty() || text.starts_with("nocache") {
        SkipIf::Run
    } else if starts("skip") {
        SkipIf::Skip(rest("skip").trim().to_owned())
    } else if starts("xfail") {
        SkipIf::ExpectFailure
    } else if starts("xleak")
        || starts("flaky")
        || (starts("info") && text.len() > 4)
        || (starts("warn") && rest("warn").starts_with(char::is_whitespace))
    {
        SkipIf::Run
    } else {
        SkipIf::Invalid(text.into_owned())
    }
}

/// Lines 3126-3138.
fn is_flaky_output(output: &[u8]) -> bool {
    let messages = "404: page not found|address already in use|connection refused|deadlock\
                    |mailbox already exists|timed out";
    Regex::new(&format!(r"(?i-u)\b({messages})\b")).expect("valid pattern").is_match(output)
}

fn diff(expected: &Expectation, actual: &[u8]) -> String {
    text_diff(expected.text(), &expected.align(actual))
}

fn text_diff(expected: &[u8], actual: &[u8]) -> String {
    let (expected, actual) = (String::from_utf8_lossy(expected), String::from_utf8_lossy(actual));
    let diff = similar::TextDiff::from_lines(expected.as_ref(), actual.as_ref());
    truncate(
        diff.unified_diff().header("expected", "actual").missing_newline_hint(false).to_string(),
    )
}

pub fn truncate(mut text: String) -> String {
    if text.len() > MAX_DIFF {
        let end = (0..=MAX_DIFF).rev().find(|i| text.is_char_boundary(*i)).unwrap_or(0);
        text.truncate(end);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skipif_output() {
        for (output, expected) in [
            ("", SkipIf::Run),
            ("nocache", SkipIf::Run),
            ("skip", SkipIf::Skip(String::new())),
            ("SKIP: no x\nmore", SkipIf::Skip(": no x".to_owned())),
            ("skipped", SkipIf::Skip("ped".to_owned())),
            ("xfail later", SkipIf::ExpectFailure),
            ("info x", SkipIf::Run),
            ("warn x", SkipIf::Run),
            ("warning", SkipIf::Invalid("warning".to_owned())),
            ("Fatal error", SkipIf::Invalid("Fatal error".to_owned())),
        ] {
            assert_eq!(skip_result(output.as_bytes()), expected, "{output}");
        }
    }

    #[test]
    fn diffs_are_cut_at_a_character() {
        let text = truncate("é".repeat(MAX_DIFF));
        assert!(text.len() <= MAX_DIFF && text.ends_with('é'));
    }

    #[test]
    fn diff_shows_only_what_differs() {
        let expected = Expectation::format(b"a %d\nb");
        assert_eq!(
            diff(&expected, b"a 1\nc"),
            "--- expected\n+++ actual\n@@ -1,2 +1,2 @@\n a %d\n-b\n+c\n"
        );
    }
}
