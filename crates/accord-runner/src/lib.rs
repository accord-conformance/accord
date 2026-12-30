//! Runs tests on an engine, as external processes only (SPEC §7).
//!
//! Line numbers refer to `run-tests.php` at php-8.6.1. The known differences from it
//! are in `docs/runner-deviations.md`.

mod exec;
mod ini;
mod pool;
mod redirect;
mod request;
mod sandbox;
mod test_run;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use accord_core::{Status, TestId, Verdict};

pub use pool::run;
use regex::Regex;
use test_run::Extra;

/// An engine that is ready to run.
#[derive(Clone, Debug)]
pub struct Engine {
    /// Absolute path of the program.
    pub binary: PathBuf,
    /// The program that answers one web request, if the engine has one.
    pub cgi: Option<PathBuf>,
    /// The phpdbg program, if the engine has one.
    pub phpdbg: Option<PathBuf>,
    /// Arguments before all others.
    pub args: Vec<String>,
    /// The option that sets one INI entry, such as `-d`.
    pub ini_flag: String,
    /// Loaded extensions, as `normalize_extension` returns them.
    pub extensions: BTreeSet<String>,
    /// Where the engine looks for extensions that are not loaded yet.
    pub extension_dir: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct Options {
    pub jobs: usize,
    pub timeout: Duration,
    /// Run the tests as this user, which needs root. Then no test can end the harness, or anything
    /// else of the user that started it.
    pub user: Option<User>,
    pub environment: TestEnv,
}

/// Variables that tell tests how to reach the servers they need. In a value, `{PWD}` is the directory of
/// the test and `{ROOT}` that of the corpus.
#[derive(Clone, Debug, Default)]
pub struct TestEnv {
    pub all: BTreeMap<String, String>,
    /// Only for tests whose ID matches.
    pub matching: Vec<Matching>,
}

#[derive(Clone, Debug)]
pub struct Matching {
    pub pattern: Regex,
    pub env: BTreeMap<String, String>,
    /// Empty files to put next to the test. Some tests look for one to see if a server runs.
    pub files: Vec<String>,
}

impl TestEnv {
    fn of(&self, test: &TestId) -> Extra {
        let id = test.to_string();
        let mut extra = Extra { env: self.all.clone(), ..Extra::default() };
        for matching in self.matching.iter().filter(|m| m.pattern.is_match(&id)) {
            extra.env.extend(matching.env.clone());
            extra.files.extend(matching.files.clone());
        }
        extra
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct User {
    pub id: u32,
    pub group: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub test: TestId,
    pub status: Status,
    pub verdict: Verdict,
    pub duration_ms: u64,
    /// How the output differs, or why the test did not run.
    pub diff: Option<String>,
    pub exit_code: Option<i32>,
}

/// Lines 3198-3209.
pub fn normalize_extension(name: &str) -> String {
    match name {
        "Zend OPcache" => "opcache".to_owned(),
        _ => name.to_lowercase(),
    }
}
