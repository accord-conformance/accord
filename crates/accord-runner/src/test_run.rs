use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use accord_core::Status;
use accord_phpt::{Expectation, Test, normalize, trim};
use regex::bytes::{Captures, Regex};

use crate::exec::{self, Capture, Output};
use crate::ini::Ini;
use crate::sandbox::Sandbox;
use crate::{Engine, Options};

const MAX_DIFF: usize = 8 << 10;

/// Memory that one process may allocate, in KiB. `sapi/cli/tests/upload_2G.phpt` needs over 2 GiB.
/// Other tests ask for as much as they can get, and an engine without a working `memory_limit`
/// would use up the machine.
const MAX_MEMORY: usize = 3 << 20;

const SIGTERM: i32 = 15;

/// Variables that SKIPIF and CLEAN must not see (lines 2338-2343 and 2764-2769).
const REQUEST_VARIABLES: [&str; 4] =
    ["REQUEST_METHOD", "QUERY_STRING", "PATH_TRANSLATED", "SCRIPT_FILENAME"];

type Env = BTreeMap<OsString, OsString>;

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

/// Runs a test like `run_test` (lines 2006-3099). `Err` means that the harness failed.
/// The flag says whether a failure is worth one retry (lines 2895-2898).
pub fn run(
    engine: &Engine,
    options: &Options,
    test: &Test,
    name: &OsStr,
    sandbox: &Sandbox,
) -> Result<(Report, bool), String> {
    if let Some(section) = test.unsupported() {
        return Ok((
            Report::without_run(Status::Unsupported, format!("--{section}-- is not implemented")),
            false,
        ));
    }
    let missing: Vec<String> =
        test.extensions().into_iter().filter(|e| !engine.extensions.contains(e)).collect();
    if !missing.is_empty() {
        let note = format!("missing extensions: {}", missing.join(", "));
        return Ok((Report::without_run(Status::MissingCapability, note), false));
    }
    let expected = test.expectation().ok_or("the test expects nothing")?;
    let run = Run { engine, options, sandbox, name };
    run.test(test, &expected)
}

struct Run<'a> {
    engine: &'a Engine,
    options: &'a Options,
    sandbox: &'a Sandbox,
    name: &'a OsStr,
}

impl Run<'_> {
    fn test(&self, test: &Test, expected: &Expectation) -> Result<(Report, bool), String> {
        let done = |status, note: &str| Ok((Report::without_run(status, note), false));
        let file = self.file("php");
        let mut env = self.environment(test);
        let base_ini = Ini::default();
        let mut ini = base_ini.clone();
        if let Some(text) = test.get("INI") {
            match self.expand_ini(text) {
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
            let output = self.helper("skip.php", code, &base_ini, &env, true)?;
            match skip_result(&output) {
                SkipIf::Run => {}
                SkipIf::ExpectFailure => expected_failure = true,
                SkipIf::Skip(reason) => return done(Status::Skip, &reason),
                SkipIf::Invalid => {
                    let output = String::from_utf8_lossy(&output);
                    let note = format!("invalid output from SKIPIF: {output}");
                    return done(Status::HarnessError, &truncate(note));
                }
            }
        }

        // Lines 2516-2539 and 2648-2652.
        let code = test.get("FILE").unwrap_or_default();
        self.sandbox.write(&file, code).map_err(|e| e.to_string())?;
        set(&mut env, "REDIRECT_STATUS", "1");
        set(&mut env, "REQUEST_METHOD", "GET");
        for name in ["PATH_TRANSLATED", "SCRIPT_FILENAME"] {
            env.entry(name.into()).or_insert_with(|| file.clone().into());
        }
        env.remove(OsStr::new("CONTENT_TYPE"));
        env.remove(OsStr::new("CONTENT_LENGTH"));
        if test.has("XLEAK") {
            set(&mut env, "ZEND_ALLOC_PRINT_LEAKS", "0");
        }

        let mut arguments = self.arguments(&ini);
        arguments.extend(["-f".into(), file.into()]);
        let mut command = self.command(test.get("ARGS"));
        command.args(arguments);
        let input = test.get("STDIN").unwrap_or_default();
        let output = self.execute(&mut command, &env, input, capture(test))?;

        let clean = match test.non_empty("CLEAN") {
            Some(code) => self.helper("clean.php", trim(code), &base_ini, &env, false)?,
            None => Vec::new(),
        };

        // A signal is part of the output, so a test can expect it (lines 1402-1405).
        let mut data = output.data.clone();
        if let Some(signal) = output.signal() {
            data.extend_from_slice(format!("\nTermsig={signal}\n").as_bytes());
        }
        let actual = normalize(&data);
        let mut report = Report {
            status: Status::Pass,
            duration: output.duration,
            note: None,
            exit_code: output.code(),
        };
        let passed = match expected.matches(&actual) {
            Ok(matches) => matches && output.status.is_some(),
            Err(error) => {
                report.status = Status::HarnessError;
                report.note = Some(error);
                return Ok((report, false));
            }
        };
        if passed {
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
        report.note = Some(diff(expected, &actual));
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
        Ok((report, ended || test.is_flaky() || is_flaky_output(&actual)))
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
    fn command(&self, args: Option<&[u8]>) -> Command {
        let mut script = format!("ulimit -d {MAX_MEMORY}; exec \"$@\"").into_bytes();
        if let Some(args) = args {
            script.extend_from_slice(b" -- ");
            script.extend_from_slice(args);
        }
        let mut command = Command::new("/bin/sh");
        command.arg("-c").arg(OsString::from_vec(script)).arg("sh").arg(&self.engine.binary);
        command
    }

    /// The same small environment on every machine (SPEC §7), then ENV (lines 2201-2220).
    fn environment(&self, test: &Test) -> Env {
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
        set(&mut env, "TEST_PHP_EXECUTABLE", &self.engine.binary);
        let escaped = shell_quote(&self.engine.binary.to_string_lossy());
        set(&mut env, "TEST_PHP_EXECUTABLE_ESCAPED", escaped);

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
    fn expand_ini(&self, text: &[u8]) -> Result<Vec<u8>, String> {
        let text = replace(text, "{PWD}", &self.sandbox.dir);
        let text = replace(&text, "{TMP}", &self.sandbox.tmp);
        let mail = Regex::new(r"(?-u)\{MAIL:(\S+)\}").expect("valid pattern");
        let text = mail.replace_all(&text, &b"tee $1 >/dev/null"[..]);
        let variable = Regex::new(r"(?-u)\{ENV:(\S+)\}").expect("valid pattern");
        let value =
            |c: &Captures| std::env::var_os(OsStr::from_bytes(&c[1])).map(OsString::into_vec);
        if let Some(unset) = variable.captures_iter(&text).find(|c| value(c).is_none()) {
            return Err(String::from_utf8_lossy(&unset[1]).into_owned());
        }
        Ok(variable.replace_all(&text, |c: &Captures| value(c).unwrap_or_default()).into_owned())
    }

    /// Runs SKIPIF or CLEAN and returns its trimmed standard output (lines 2334-2370 and
    /// 2745-2772).
    fn helper(
        &self,
        extension: &str,
        code: &[u8],
        ini: &Ini,
        env: &Env,
        skip: bool,
    ) -> Result<Vec<u8>, String> {
        let file = self.file(extension);
        self.sandbox.write(&file, code).map_err(|e| e.to_string())?;
        let mut ini = ini.clone();
        ini.merge(b"opcache.file_cache=\nopcache.file_cache_only=0");
        let mut env = env.clone();
        for name in REQUEST_VARIABLES {
            env.remove(OsStr::new(name));
        }
        if skip {
            ini.merge(b"display_errors=1\ndisplay_startup_errors=0");
            set(&mut env, "TEST_PHP_EVALUATING_SKIPIF", "1");
        }
        let mut command = self.command(None);
        command.args(self.arguments(&ini)).arg("-f").arg(&file);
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

fn set(env: &mut Env, name: impl AsRef<OsStr>, value: impl AsRef<OsStr>) {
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
enum SkipIf {
    Run,
    Skip(String),
    ExpectFailure,
    Invalid,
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
        SkipIf::Invalid
    }
}

/// Lines 3126-3138.
fn is_flaky_output(output: &[u8]) -> bool {
    let messages = "404: page not found|address already in use|connection refused|deadlock\
                    |mailbox already exists|timed out";
    Regex::new(&format!(r"(?i-u)\b({messages})\b")).expect("valid pattern").is_match(output)
}

fn diff(expected: &Expectation, actual: &[u8]) -> String {
    let actual = expected.align(actual);
    let (expected, actual) =
        (String::from_utf8_lossy(expected.text()), String::from_utf8_lossy(&actual));
    let diff = similar::TextDiff::from_lines(expected.as_ref(), actual.as_ref());
    truncate(
        diff.unified_diff().header("expected", "actual").missing_newline_hint(false).to_string(),
    )
}

fn truncate(mut text: String) -> String {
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
            ("warning", SkipIf::Invalid),
            ("Fatal error", SkipIf::Invalid),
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
