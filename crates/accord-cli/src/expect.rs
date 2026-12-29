//! `accord expect`: writes `expected.toml`, or checks a run against it (SPEC §5, §9).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use accord_core::{Format, Status, TestId, validate_toml};
use serde::{Deserialize, Serialize};

use crate::results::Results;
use crate::{Result, at};

#[derive(clap::Args)]
pub struct Args {
    /// A result file of the engine. When repeated, a test that failed in any of them is expected
    /// to fail, which covers tests that do not always give the same result
    #[arg(long, required = true)]
    from: Vec<PathBuf>,
    /// The file to update or check [default: engines/<engine>/expected.toml]
    #[arg(long)]
    file: Option<PathBuf>,
    /// Change nothing, and fail if a test failed that the file does not list
    #[arg(long)]
    check: bool,
    /// With --check, also fail if a listed test passed
    #[arg(long, requires = "check")]
    strict: bool,
}

#[derive(Default, Deserialize, Serialize)]
struct File {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    fail: Vec<Entry>,
}

#[derive(Deserialize, Serialize)]
struct Entry {
    test: TestId,
    reason: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    issue: Option<String>,
}

pub fn run(args: &Args) -> Result<String> {
    let runs = args.from.iter().map(|p| Results::read(p)).collect::<Result<Vec<_>>>()?;
    let engine = &runs[0].engine;
    if let Some(other) = runs.iter().find(|r| r.engine != *engine) {
        return Err(format!("the result files are of {engine} and {}", other.engine));
    }
    let path = args
        .file
        .clone()
        .unwrap_or_else(|| Path::new("engines").join(engine).join("expected.toml"));
    let text = fs::read_to_string(&path).map_err(at(&path))?;
    validate_toml(Format::Expected, &text)
        .map_err(|e| format!("{}: {}", path.display(), e.join("; ")))?;
    let file: File = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;

    let tests = merge(&runs);
    if args.check {
        return check(&file, &tests, args.strict, &path);
    }
    let (file, added, removed) = update(file, &tests);
    let total = file.fail.len();
    let body = toml::to_string(&file).map_err(|e| e.to_string())?;
    // The comments above the first entry are about the whole file.
    let header: String =
        text.lines().take_while(|l| l.starts_with('#')).fold(String::new(), |h, l| h + l + "\n");
    let gap = if header.is_empty() || body.is_empty() { "" } else { "\n" };
    fs::write(&path, format!("{header}{gap}{body}")).map_err(at(&path))?;
    Ok(format!("{}: {total} tests, {added} added, {removed} removed", path.display()))
}

/// The status that counts for each test: a failure, if there was one.
fn merge(runs: &[Results]) -> BTreeMap<&TestId, Status> {
    let mut tests = BTreeMap::new();
    for (test, status) in runs.iter().flat_map(|r| &r.tests) {
        let entry = tests.entry(test).or_insert(*status);
        if status.is_failure() && !entry.is_failure() {
            *entry = *status;
        }
    }
    tests
}

/// Adds the tests that failed and removes those that did not. A listed test that did not run
/// stays, so that a run with `--filter` can be used.
fn update(file: File, tests: &BTreeMap<&TestId, Status>) -> (File, usize, usize) {
    let before = file.fail.len();
    let mut entries: BTreeMap<TestId, Entry> =
        file.fail.into_iter().map(|e| (e.test.clone(), e)).collect();
    entries.retain(|test, _| tests.get(test).is_none_or(|s| s.is_failure()));
    let removed = before - entries.len();
    let mut added = 0;
    for (test, status) in tests.iter().filter(|(_, s)| s.is_failure()) {
        entries.entry((*test).clone()).or_insert_with(|| {
            added += 1;
            let reason = format!("not examined yet ({status})");
            Entry { test: (*test).clone(), reason, issue: None }
        });
    }
    (File { fail: entries.into_values().collect() }, added, removed)
}

fn check(
    file: &File,
    tests: &BTreeMap<&TestId, Status>,
    strict: bool,
    path: &Path,
) -> Result<String> {
    let listed: BTreeSet<_> = file.fail.iter().map(|e| &e.test).collect();
    let failed = tests.iter().filter(|(_, s)| s.is_failure()).count();
    let unexpected: Vec<_> =
        tests.iter().filter(|(t, s)| s.is_failure() && !listed.contains(*t)).collect();
    let stale: Vec<_> =
        tests.iter().filter(|(t, s)| **s == Status::Pass && listed.contains(*t)).collect();

    let mut out = format!(
        "{failed} tests failed, {} of them not listed in {}. {} listed tests passed.\n",
        unexpected.len(),
        path.display(),
        stale.len()
    );
    for (title, tests) in [("Unexpected failures", &unexpected), ("Stale expectations", &stale)] {
        if !tests.is_empty() {
            let _ = writeln!(out, "\n{title}:\n");
            for (test, status) in tests {
                let _ = writeln!(out, "- `{test}`: {status}");
            }
        }
    }
    out.truncate(out.trim_end().len());
    if unexpected.is_empty() && !(strict && !stale.is_empty()) { Ok(out) } else { Err(out) }
}
