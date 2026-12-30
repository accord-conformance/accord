//! `accord classify`: tests that may be `zend-artifact`, and a check of the reviewed verdicts
//! (SPEC §3, §6).
//!
//! It never writes a verdict. That needs an entry in `classification/` that people have reviewed.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use accord_core::{Status, TestId};
use accord_phpt::Test;
use regex::Regex;

use crate::classification::Classification;
use crate::php_src::{REPO, Release};
use crate::results::Results;
use crate::run::{COMMUNITY_DIR, Source, find_tests, glob, resolve};
use crate::{Result, at};

/// The heuristics of SPEC §3, in its order.
const HEURISTICS: [&str; 7] = [
    "--XLEAK--",
    "opcache. in --INI--",
    "zend_test in --EXTENSIONS--",
    "memory_get_usage",
    "gc_status",
    "debug_zval_dump",
    "ZEND_DEBUG",
];

#[derive(clap::Args)]
pub struct Args {
    /// List the tests that match a zend-artifact heuristic and have no reviewed verdict
    #[arg(long, required_unless_present = "check", conflicts_with = "check")]
    candidates: bool,
    /// Fail if entries conflict or match no test
    #[arg(long, conflicts_with_all = ["filter", "from", "output"])]
    check: bool,
    /// Look only at tests whose ID matches, e.g. 'php-src:Zend/tests/**'; can be repeated
    #[arg(long)]
    filter: Vec<String>,
    /// Show the status of each candidate in this result file; can be repeated
    #[arg(long)]
    from: Vec<PathBuf>,
    /// Use this php-src release instead of the newest one
    #[arg(long, value_name = "TAG")]
    php_src: Option<String>,
    /// Write the list here instead of printing it
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Where php-src is checked out
    #[arg(long, default_value = "corpus/php-src")]
    corpus_dir: PathBuf,
    /// Where Accord's own tests are, which can have reviewed verdicts too
    #[arg(long, value_name = "DIR", default_value = COMMUNITY_DIR)]
    community_dir: PathBuf,
    /// The reviewed verdicts
    #[arg(long, value_name = "DIR", default_value = "classification")]
    classification: PathBuf,
    /// The php-src repository to read
    #[arg(long, default_value = REPO)]
    repo: String,
}

pub fn run(args: &Args) -> Result<String> {
    let classification = Classification::read(&args.classification)?;
    let filters = args.filter.iter().map(|f| glob(f)).collect::<Result<Vec<_>>>()?;
    let runs = args.from.iter().map(|p| Results::read(p)).collect::<Result<Vec<_>>>()?;
    let release = resolve(&args.repo, args.php_src.as_deref(), &args.corpus_dir)?;
    if let Some(other) = runs.iter().find(|r| r.php_src != release.tag) {
        return Err(format!(
            "the results of {} are on {}, not {}",
            other.engine, other.php_src, release.tag
        ));
    }
    let mut tests = Vec::new();
    find_tests(Source::PhpSrc, &args.corpus_dir, &mut tests)?;
    if args.check {
        find_tests(Source::Community, &args.community_dir, &mut tests)?;
    }
    tests.sort();
    if args.check {
        return check(&classification, &tests, &release);
    }
    tests.retain(|t| filters.is_empty() || filters.iter().any(|f| f.is_match(&t.to_string())));

    let reviewed = classification.apply(&tests).verdicts;
    let heuristics = Heuristics::new();
    let mut done = 0;
    let mut candidates = BTreeMap::new();
    let mut unreadable = Vec::new();
    for id in &tests {
        match Test::read(&args.corpus_dir.join(id.path())) {
            Ok(test) => {
                let matches = heuristics.matches(&test);
                if matches.is_empty() {
                    continue;
                }
                if reviewed.contains_key(id) {
                    done += 1;
                } else {
                    candidates.insert(id.clone(), matches);
                }
            }
            Err(error) => unreadable.push(format!("`{id}`: {error}")),
        }
    }
    let list = report(&release, tests.len(), done, &candidates, &unreadable, &runs);
    let Some(path) = &args.output else { return Ok(list) };
    fs::write(path, list + "\n").map_err(at(path))?;
    Ok(format!("{}: {} candidates in {} tests", path.display(), candidates.len(), tests.len()))
}

fn check(classification: &Classification, tests: &[TestId], release: &Release) -> Result<String> {
    let applied = classification.apply(tests);
    let mut problems = Vec::new();
    for (title, list) in [
        ("Entries that conflict", &applied.conflicts),
        ("Entries that match no test", &applied.unused),
    ] {
        if !list.is_empty() {
            problems.push(format!("{title} in {}:\n- {}", release.tag, list.join("\n- ")));
        }
    }
    if problems.is_empty() {
        Ok(format!(
            "{} of {} tests in {} and Accord's own have a reviewed verdict",
            applied.verdicts.len(),
            tests.len(),
            release.tag
        ))
    } else {
        Err(problems.join("\n\n"))
    }
}

/// A heuristic, as an index into `HEURISTICS`, and the text that matched it.
type Match = (usize, String);

struct Heuristics {
    /// PHP function names, which are not case-sensitive.
    functions: Vec<(usize, Regex)>,
}

impl Heuristics {
    fn new() -> Self {
        let function = |i: usize| {
            let pattern = format!(r"(?i)\b{}\b", HEURISTICS[i]);
            (i, Regex::new(&pattern).expect("valid pattern"))
        };
        Self { functions: (3..=5).map(function).collect() }
    }

    fn matches(&self, test: &Test) -> Vec<Match> {
        let text = |section| String::from_utf8_lossy(test.get(section).unwrap_or_default());
        let mut found = Vec::new();
        if test.has("XLEAK") {
            found.push((0, "--XLEAK--".to_owned()));
        }
        let settings = text("INI");
        let settings = settings.lines().map(str::trim).filter(|l| l.starts_with("opcache."));
        found.extend(settings.map(|l| (1, l.to_owned())));
        if test.extensions().iter().any(|e| e == "zend_test") {
            found.push((2, "zend_test".to_owned()));
        }
        let code = text("FILE");
        for (i, function) in &self.functions {
            if function.is_match(&code) {
                found.push((*i, HEURISTICS[*i].to_owned()));
            }
        }
        if ["SKIPIF", "FILE"].iter().any(|s| text(s).contains(HEURISTICS[6])) {
            found.push((6, HEURISTICS[6].to_owned()));
        }
        found
    }
}

fn report(
    release: &Release,
    total: usize,
    reviewed: usize,
    candidates: &BTreeMap<TestId, Vec<Match>>,
    unreadable: &[String],
    runs: &[Results],
) -> String {
    let tag = &release.tag;
    let mut out = format!(
        "# `zend-artifact` candidates in {tag}\n\n\
         {} of {total} tests match a heuristic of SPEC §3 and have no reviewed verdict. {reviewed} more match and\n\
         are reviewed. A match is only a suggestion: a test can use a\n\
         listed setting or function and still check behavior that every engine should have. Each candidate\n\
         is scored until an entry in `classification/` that people have reviewed says otherwise.\n\n\
         | Heuristic | Candidates |",
        candidates.len()
    );
    for run in runs {
        let _ = write!(out, " Passed by {} |", run.engine);
    }
    let _ = writeln!(out, "\n|---|--:|{}", "--:|".repeat(runs.len()));
    for (i, name) in HEURISTICS.iter().enumerate() {
        let tests: Vec<_> = candidates
            .iter()
            .filter(|(_, m)| m.iter().any(|(h, _)| *h == i))
            .map(|c| c.0)
            .collect();
        let _ = write!(out, "| `{name}` | {} |", tests.len());
        for run in runs {
            let passed = |t: &&&TestId| run.tests.get(t) == Some(&Status::Pass);
            let _ = write!(out, " {} |", tests.iter().filter(passed).count());
        }
        out.push('\n');
    }
    out.push_str("\nA test can match several heuristics.\n");

    let mut areas: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for candidate in candidates {
        areas.entry(candidate.0.area()).or_default().push(candidate);
    }
    for (area, tests) in areas {
        let _ = write!(out, "\n## {area} ({})\n\n| Test | Matched |", tests.len());
        for run in runs {
            let _ = write!(out, " {} |", run.engine);
        }
        let _ = writeln!(out, "\n|---|---|{}", "---|".repeat(runs.len()));
        for (test, matches) in tests {
            let path = test.path();
            let name = path.strip_prefix(&format!("{area}/")).unwrap_or(path);
            let matched: Vec<_> =
                matches.iter().map(|(_, text)| format!("`{}`", text.replace('|', "\\|"))).collect();
            let _ = write!(
                out,
                "| [{name}](https://github.com/php/php-src/blob/{tag}/{path}) | {} |",
                matched.join(", ")
            );
            for run in runs {
                let status = run.tests.get(test).map_or("not run".to_owned(), Status::to_string);
                let _ = write!(out, " {status} |");
            }
            out.push('\n');
        }
    }
    if !unreadable.is_empty() {
        out.push_str("\n## Not examined\n\nThese files are not valid tests.\n\n");
        for line in unreadable {
            let _ = writeln!(out, "- {line}");
        }
    }
    out.truncate(out.trim_end().len());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matches(sections: &str) -> Vec<Match> {
        let text = format!("--TEST--\nzend_test gc_status\n{sections}\n--EXPECT--\n");
        Heuristics::new().matches(&Test::parse(text.as_bytes(), |_| None).unwrap())
    }

    #[test]
    fn every_heuristic() {
        for (sections, expected) in [
            ("--FILE--\n--XLEAK--\nwhy", (0, "--XLEAK--")),
            ("--INI--\na=1\n opcache.jit=0\n--FILE--", (1, "opcache.jit=0")),
            ("--EXTENSIONS--\nffi\nzend_test\n--FILE--", (2, "zend_test")),
            ("--FILE--\nMemory_Get_Usage()", (3, "memory_get_usage")),
            ("--FILE--\ngc_status()", (4, "gc_status")),
            ("--FILE--\ndebug_zval_dump(1)", (5, "debug_zval_dump")),
            ("--SKIPIF--\nZEND_DEBUG\n--FILE--", (6, "ZEND_DEBUG")),
        ] {
            assert_eq!(matches(sections), [(expected.0, expected.1.to_owned())], "{sections}");
        }
    }

    #[test]
    fn similar_text_does_not_match() {
        for sections in [
            "--FILE--\nini_get('opcache.jit')",
            "--INI--\nzend_test.x=1\n--FILE--\nzend_test()",
            "--FILE--\nmy_gc_status_2()",
            "--EXTENSIONS--\nopcache\n--FILE--",
        ] {
            assert_eq!(matches(sections), [], "{sections}");
        }
    }
}
