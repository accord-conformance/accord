//! `accord compare`: what differs between two runs or two engines (SPEC §9).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use accord_core::Status;

use crate::Result;
use crate::results::Results;

#[derive(clap::Args)]
pub struct Args {
    /// The result file to compare from
    a: PathBuf,
    /// The result file to compare with
    b: PathBuf,
}

pub fn run(args: &Args) -> Result<String> {
    Ok(report(&Results::read(&args.a)?, &Results::read(&args.b)?))
}

/// Markdown, like the summary of `accord run`.
fn report(a: &Results, b: &Results) -> String {
    let mut out = String::new();
    for (label, side) in [("A", a), ("B", b)] {
        let _ = writeln!(
            out,
            "- {label}: {} ({}) on {}, {} tests",
            side.engine,
            side.version,
            side.php_src,
            side.tests.len()
        );
    }

    let mut same = 0;
    let mut changes: BTreeMap<(Status, Status), Vec<_>> = BTreeMap::new();
    for (test, from) in &a.tests {
        match b.tests.get(test) {
            Some(to) if to == from => same += 1,
            Some(to) => changes.entry((*from, *to)).or_default().push(test),
            None => {}
        }
    }
    let differ: usize = changes.values().map(Vec::len).sum();
    let _ = writeln!(out, "\n{same} tests have the same status and {differ} differ.");

    if !changes.is_empty() {
        out.push_str("\n| A | B | Tests |\n|---|---|--:|\n");
        for ((from, to), tests) in &changes {
            let _ = writeln!(out, "| {from} | {to} | {} |", tests.len());
        }
    }
    for ((from, to), tests) in &changes {
        section(&mut out, &format!("{from} → {to}"), tests);
    }
    for (title, side, other) in [("Only in A", a, b), ("Only in B", b, a)] {
        let tests: Vec<_> = side.tests.keys().filter(|t| !other.tests.contains_key(t)).collect();
        section(&mut out, title, &tests);
    }
    out.truncate(out.trim_end().len());
    out
}

fn section(out: &mut String, title: &str, tests: &[&accord_core::TestId]) {
    if tests.is_empty() {
        return;
    }
    let _ = writeln!(out, "\n## {title}\n");
    for test in tests {
        let _ = writeln!(out, "- `{test}`");
    }
}
