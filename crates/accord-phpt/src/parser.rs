use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;

use crate::Expectation;

/// Lines 4022-4031.
const SECTIONS: [&str; 34] = [
    "EXPECT",
    "EXPECTF",
    "EXPECTREGEX",
    "EXPECTREGEX_EXTERNAL",
    "EXPECT_EXTERNAL",
    "EXPECTF_EXTERNAL",
    "EXPECTHEADERS",
    "POST",
    "POST_RAW",
    "GZIP_POST",
    "DEFLATE_POST",
    "PUT",
    "GET",
    "COOKIE",
    "ARGS",
    "FILE",
    "FILEEOF",
    "FILE_EXTERNAL",
    "REDIRECTTEST",
    "CAPTURE_STDIO",
    "STDIN",
    "CGI",
    "PHPDBG",
    "INI",
    "ENV",
    "EXTENSIONS",
    "SKIPIF",
    "XFAIL",
    "XLEAK",
    "CLEAN",
    "CREDITS",
    "DESCRIPTION",
    "CONFLICTS",
    "FLAKY",
];

/// Sections that need the CGI program when they are not empty (lines 4081-4092).
const CGI_SECTIONS: [&str; 8] =
    ["GET", "POST", "GZIP_POST", "DEFLATE_POST", "POST_RAW", "PUT", "COOKIE", "EXPECTHEADERS"];

/// The programs of PHP that tests can need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sapi {
    Cli,
    Cgi,
    Phpdbg,
}

/// A parsed `.phpt` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Test {
    sections: BTreeMap<String, Vec<u8>>,
}

/// Why `run-tests.php` would report a file as BORK.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Malformed(pub String);

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Malformed {}

impl Test {
    /// Reads a test, including the files that its `*_EXTERNAL` sections name.
    pub fn read(path: &Path) -> Result<Self, Malformed> {
        let text = fs::read(path).map_err(|e| Malformed(format!("cannot read test: {e}")))?;
        let dir = path.parent().unwrap_or(Path::new("."));
        Self::parse(&text, |name| fs::read(dir.join(name)).ok())
    }

    /// Parses a test. `external` returns the contents of a file next to it.
    pub fn parse(
        text: &[u8],
        external: impl Fn(&str) -> Option<Vec<u8>>,
    ) -> Result<Self, Malformed> {
        let mut test = Self { sections: read_sections(text)? };
        test.process(external)?;
        Ok(test)
    }

    /// Lines 4170-4213.
    fn process(&mut self, external: impl Fn(&str) -> Option<Vec<u8>>) -> Result<(), Malformed> {
        if self.has("REDIRECTTEST") {
            return Ok(());
        }
        let files = ["FILE", "FILEEOF", "FILE_EXTERNAL"].iter().filter(|s| self.has(s)).count();
        if !self.has("PHPDBG") && files != 1 {
            return Err(Malformed("missing section --FILE--".to_owned()));
        }
        if let Some(mut file) = self.sections.remove("FILEEOF") {
            while file.last().is_some_and(|b| b"\r\n".contains(b)) {
                file.pop();
            }
            self.sections.insert("FILE".to_owned(), file);
        }
        for name in ["FILE", "EXPECT", "EXPECTF", "EXPECTREGEX"] {
            let Some(path) = self.get(&format!("{name}_EXTERNAL")) else { continue };
            let path = String::from_utf8_lossy(path).replace("..", "").trim().to_owned();
            let content = external(path.trim_start_matches('/'))
                .ok_or_else(|| Malformed(format!("could not load --{name}_EXTERNAL-- {path}")))?;
            self.sections.insert(name.to_owned(), content);
        }
        if ["EXPECT", "EXPECTF", "EXPECTREGEX"].iter().filter(|s| self.has(s)).count() != 1 {
            return Err(Malformed(
                "missing section --EXPECT--, --EXPECTF-- or --EXPECTREGEX--".to_owned(),
            ));
        }
        // The commands for phpdbg are its input.
        if let Some(commands) = self.get("PHPDBG").filter(|_| !self.has("STDIN")) {
            let input = [commands, b"\n"].concat();
            self.sections.insert("STDIN".to_owned(), input);
        }
        Ok(())
    }

    pub fn has(&self, section: &str) -> bool {
        self.sections.contains_key(section)
    }

    pub fn get(&self, section: &str) -> Option<&[u8]> {
        self.sections.get(section).map(Vec::as_slice)
    }

    /// The section, unless PHP's `empty()` holds for it: `sectionNotEmpty`, line 4060.
    pub fn non_empty(&self, section: &str) -> Option<&[u8]> {
        self.get(section).filter(|text| !matches!(*text, b"" | b"0"))
    }

    /// The program that runs the test: `isCGI`, lines 4081-4092, and line 2106.
    pub fn sapi(&self) -> Sapi {
        if self.has("PHPDBG") {
            Sapi::Phpdbg
        } else if self.has("CGI") || CGI_SECTIONS.iter().any(|s| self.non_empty(s).is_some()) {
            Sapi::Cgi
        } else {
            Sapi::Cli
        }
    }

    /// Whether the test mentions `.phpt` files, so that it may open or list them.
    pub fn uses_test_files(&self) -> bool {
        let mentions =
            |name: &&str| self.get(name).is_some_and(|text| text.windows(4).any(|w| w == b"phpt"));
        ["FILE", "EXPECT", "EXPECTF", "EXPECTREGEX"].iter().any(mentions)
    }

    pub fn extensions(&self) -> Vec<String> {
        self.lines("EXTENSIONS")
    }

    /// Lines 3536-3541. Tests that share a key must not run at the same time.
    pub fn conflicts(&self) -> Vec<String> {
        conflict_keys(self.get("CONFLICTS").unwrap_or_default())
    }

    fn lines(&self, section: &str) -> Vec<String> {
        let text = String::from_utf8_lossy(self.get(section).unwrap_or_default());
        text.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect()
    }

    /// The expected output, or `None` for a `REDIRECTTEST`.
    pub fn expectation(&self) -> Option<Expectation> {
        if let Some(text) = self.get("EXPECTF") {
            return Some(Expectation::format(text));
        }
        if let Some(text) = self.get("EXPECTREGEX") {
            return Some(Expectation::regex(text));
        }
        self.get("EXPECT").map(Expectation::exact)
    }

    /// Whether the test needs a large part of the machine's memory. Such tests check first that they may
    /// run, or that enough memory is free.
    pub fn is_heavy(&self) -> bool {
        self.get("SKIPIF").is_some_and(|code| {
            let code = String::from_utf8_lossy(code);
            code.contains("RUN_RESOURCE_HEAVY_TESTS") || code.contains("/proc/meminfo")
        })
    }

    /// Whether a failure is worth one retry (lines 3101-3124).
    pub fn is_flaky(&self) -> bool {
        let contains = |section, needle: &str| {
            self.get(section).is_some_and(|t| String::from_utf8_lossy(t).contains(needle))
        };
        self.has("FLAKY")
            || contains("SKIPIF", "SKIP_PERF_SENSITIVE")
            || self.get("FILE").is_some_and(|file| {
                regex::bytes::Regex::new(
                    r"(?i-u)\b(disk_free_space|hrtime|microtime|sleep|usleep)\(",
                )
                .expect("valid pattern")
                .is_match(file)
            })
    }
}

/// Reads the text of a `--CONFLICTS--` section or a `CONFLICTS` file.
pub fn conflict_keys(text: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(text);
    let keys = text.lines().map(|l| l.split('#').next().unwrap_or_default().trim());
    keys.filter(|k| !k.is_empty()).map(str::to_owned).collect()
}

/// Lines 4106-4165.
fn read_sections(text: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, Malformed> {
    let mut lines = text.split_inclusive(|b| *b == b'\n');
    if !lines.next().ok_or_else(|| Malformed("empty test".to_owned()))?.starts_with(b"--TEST--") {
        return Err(Malformed("tests must start with --TEST--".to_owned()));
    }
    let mut sections = BTreeMap::from([("TEST".to_owned(), Vec::new())]);
    let mut section = "TEST".to_owned();
    let mut done = false;
    for line in lines {
        if let Some(name) = section_name(line) {
            if sections.get(name).is_some_and(|text| !matches!(text.as_slice(), b"" | b"0")) {
                return Err(Malformed(format!("duplicated {name} section")));
            }
            if name != "TEST" && name != "WHITESPACE_SENSITIVE" && !SECTIONS.contains(&name) {
                return Err(Malformed(format!("Unknown section \"{name}\"")));
            }
            sections.insert(name.to_owned(), Vec::new());
            section = name.to_owned();
            done = false;
            continue;
        }
        if !done {
            sections.get_mut(&section).expect("inserted above").extend_from_slice(line);
        }
        if matches!(section.as_str(), "FILE" | "FILEEOF" | "FILE_EXTERNAL")
            && line.strip_prefix(b"===DONE===").is_some_and(|rest| rest.trim_ascii().is_empty())
        {
            done = true;
        }
    }
    Ok(sections)
}

/// `/^--([_A-Z]+)--/`
fn section_name(line: &[u8]) -> Option<&str> {
    let rest = line.strip_prefix(b"--")?;
    let end = rest.iter().position(|b| !(b.is_ascii_uppercase() || *b == b'_'))?;
    if end == 0 || !rest[end..].starts_with(b"--") {
        return None;
    }
    std::str::from_utf8(&rest[..end]).ok()
}

/// PHP's `trim()`.
pub fn trim(text: &[u8]) -> &[u8] {
    let keep = |b: &u8| !b" \t\n\r\0\x0B".contains(b);
    let Some(start) = text.iter().position(keep) else { return b"" };
    let end = text.iter().rposition(keep).expect("found from the front");
    &text[start..=end]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Test, Malformed> {
        Test::parse(text.as_bytes(), |name| (name == "x.inc").then(|| b"external".to_vec()))
    }

    fn error(text: &str) -> String {
        parse(text).unwrap_err().0
    }

    #[test]
    fn reads_sections() {
        let test =
            parse("--TEST--\nname\n--FILE--\n<?php\n--not a section--\n--EXPECT--\nx\n").unwrap();
        assert_eq!(test.get("FILE").unwrap(), b"<?php\n--not a section--\n");
        assert_eq!(test.get("TEST").unwrap(), b"name\n");
        assert!(!test.has("SKIPIF"));
    }

    #[test]
    fn file_stops_after_done_marker() {
        let test = parse("--TEST--\n--FILE--\na\n===DONE===\nignored\n--EXPECT--\nx\n").unwrap();
        assert_eq!(test.get("FILE").unwrap(), b"a\n===DONE===\n");
    }

    #[test]
    fn fileeof_loses_final_newlines() {
        let test = parse("--TEST--\n--FILEEOF--\na\r\n\n--EXPECT--\nx\n").unwrap();
        assert_eq!(test.get("FILE").unwrap(), b"a");
    }

    #[test]
    fn external_files_cannot_leave_the_directory() {
        let test = parse("--TEST--\n--FILE_EXTERNAL--\n../x.inc\n--EXPECT--\n").unwrap();
        assert_eq!(test.get("FILE").unwrap(), b"external");
        assert!(
            error("--TEST--\n--FILE_EXTERNAL--\nno.inc\n--EXPECT--\n").contains("could not load")
        );
    }

    #[test]
    fn malformed_tests() {
        assert_eq!(error(""), "empty test");
        assert_eq!(error("x"), "tests must start with --TEST--");
        assert_eq!(error("--TEST--\n--NOPE--\n"), "Unknown section \"NOPE\"");
        assert_eq!(error("--TEST--\n--FILE--\na\n--FILE--\nb\n"), "duplicated FILE section");
        assert_eq!(error("--TEST--\n--EXPECT--\n"), "missing section --FILE--");
        assert!(error("--TEST--\n--FILE--\n").starts_with("missing section --EXPECT--"));
        assert!(
            error("--TEST--\n--FILE--\n--EXPECT--\n--EXPECTF--\n").starts_with("missing section")
        );
    }

    #[test]
    fn programs() {
        let with =
            |extra: &str| parse(&format!("--TEST--\n--FILE--\n--EXPECT--\n{extra}")).unwrap();
        assert_eq!(with("").sapi(), Sapi::Cli);
        assert_eq!(with("--CGI--\n").sapi(), Sapi::Cgi);
        assert_eq!(with("--GET--\na=1\n").sapi(), Sapi::Cgi);
        assert_eq!(with("--GET--\n").sapi(), Sapi::Cli);
        assert_eq!(with("--PHPDBG--\nq\n").sapi(), Sapi::Phpdbg);
    }

    #[test]
    fn phpdbg_commands_are_the_input() {
        let test = parse("--TEST--\n--PHPDBG--\nr\nq\n--EXPECT--\n").unwrap();
        assert_eq!(test.get("STDIN").unwrap(), b"r\nq\n\n");
        let test = parse("--TEST--\n--PHPDBG--\nr\n--STDIN--\nx\n--EXPECT--\n").unwrap();
        assert_eq!(test.get("STDIN").unwrap(), b"x\n");
    }

    #[test]
    fn mentions_of_test_files() {
        let uses = |file: &str| {
            parse(&format!("--TEST--\nphpt\n--FILE--\n{file}\n--EXPECT--\n"))
                .unwrap()
                .uses_test_files()
        };
        assert!(uses("basename(__FILE__, 'php') . 'phpt'"));
        assert!(!uses("x.php"));
    }

    #[test]
    fn conflicts_ignore_comments() {
        let test =
            parse("--TEST--\n--CONFLICTS--\n# why\nall # x\n\ndb\n--FILE--\n--EXPECT--\n").unwrap();
        assert_eq!(test.conflicts(), ["all", "db"]);
    }

    #[test]
    fn heavy_tests() {
        let with = |code: &str| {
            parse(&format!("--TEST--\n--SKIPIF--\n{code}\n--FILE--\n--EXPECT--\n")).unwrap()
        };
        assert!(with("if (!getenv('RUN_RESOURCE_HEAVY_TESTS')) die('skip');").is_heavy());
        assert!(with("file_get_contents('/proc/meminfo')").is_heavy());
        assert!(!with("die('skip');").is_heavy());
    }

    #[test]
    fn flaky_functions() {
        let with =
            |file: &str| parse(&format!("--TEST--\n--FILE--\n{file}\n--EXPECT--\n")).unwrap();
        assert!(with("USleep(1);").is_flaky());
        assert!(!with("my_sleep(1);").is_flaky());
    }

    #[test]
    fn trims_like_php() {
        assert_eq!(trim(b" \0\x0Ba\x0C\n"), b"a\x0C");
        assert_eq!(trim(b"\n\n"), b"");
    }
}
