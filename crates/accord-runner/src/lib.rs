//! Runs tests on an engine, as external processes only (SPEC §7).
//!
//! Line numbers refer to `run-tests.php` at php-8.6.1. The known differences from it
//! are in `docs/runner-deviations.md`.

mod exec;
mod ini;
mod pool;
mod sandbox;
mod test_run;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use accord_core::{Status, TestId, Verdict};

pub use pool::run;

/// An engine that is ready to run.
#[derive(Clone, Debug)]
pub struct Engine {
    /// Absolute path of the program.
    pub binary: PathBuf,
    /// Arguments before all others.
    pub args: Vec<String>,
    /// The option that sets one INI entry, such as `-d`.
    pub ini_flag: String,
    /// Loaded extensions, as `normalize_extension` returns them.
    pub extensions: BTreeSet<String>,
}

#[derive(Clone, Debug)]
pub struct Options {
    pub jobs: usize,
    pub timeout: Duration,
    /// Run the tests as this user, which needs root. Then no test can end the harness, or anything
    /// else of the user that started it.
    pub user: Option<User>,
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
