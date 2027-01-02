//! `accord run`: the corpus on one engine (SPEC §7, §9).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::{BufWriter, IsTerminal, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use accord_core::{Status, TestId, Verdict};
use accord_runner::{Options, Outcome, User};
use regex::Regex;
use serde::Serialize;

use crate::classification::Classification;
use crate::engine::Config;
use crate::git::{checkout, git};
use crate::php_src::{REPO, Release, Releases};
use crate::{Result, at, test_env};

/// The release whose `run-tests.php` the runner follows, and that file's git object. A
/// newer release with the same file is supported too (SPEC §7).
const SUPPORTED_TAG: &str = "php-8.6.1";
const SUPPORTED_RUN_TESTS: &str = "a31c4804b50f247124088e2197755811663982f6";

/// Accord's own tests (SPEC §8), relative to the root of the repository.
pub const COMMUNITY_DIR: &str = "corpus/community";

/// Where a test comes from. The names are the first part of a test ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Source {
    PhpSrc,
    Community,
}

#[derive(clap::Args)]
pub struct Args {
    /// The engine's engine.toml
    #[arg(long)]
    engine: PathBuf,
    /// Use this program instead of building the engine
    #[arg(long)]
    binary: Option<PathBuf>,
    /// The tests to run
    #[arg(long, value_enum, value_delimiter = ',', default_value = "php-src,community")]
    corpus: Vec<Source>,
    /// Run only tests whose ID matches, e.g. 'php-src:Zend/tests/**'; can be repeated
    #[arg(long)]
    filter: Vec<String>,
    /// Use this php-src release instead of the newest one, to reproduce a result
    #[arg(long, value_name = "TAG")]
    php_src: Option<String>,
    /// Where to write the result file
    #[arg(short, long, default_value = "results.json")]
    output: PathBuf,
    /// Tests to run at the same time [default: number of CPUs]
    #[arg(short, long)]
    jobs: Option<usize>,
    /// Seconds before a test is stopped
    #[arg(long, default_value_t = 60)]
    timeout: u64,
    /// Run the tests as this user, so that they cannot end Accord. Needs root
    #[arg(long, value_name = "UID:GID", value_parser = user)]
    user: Option<User>,
    /// The servers that tests can use, such as services/env.toml
    #[arg(long, value_name = "FILE")]
    test_env: Option<PathBuf>,
    /// Where php-src is checked out
    #[arg(long, default_value = "corpus/php-src")]
    corpus_dir: PathBuf,
    /// Where Accord's own tests are
    #[arg(long, value_name = "DIR", default_value = COMMUNITY_DIR)]
    community_dir: PathBuf,
    /// The reviewed verdicts
    #[arg(long, value_name = "DIR", default_value = "classification")]
    classification: PathBuf,
    /// The php-src repository to read
    #[arg(long, default_value = REPO)]
    repo: String,
    /// Where engines are built
    #[arg(long, default_value = "target/engines")]
    engine_cache: PathBuf,
}

// The field order is the key order of the file.
#[derive(Serialize)]
struct ResultFile<'a> {
    harness: Harness,
    engine: EngineRef<'a>,
    corpus: Corpus<'a>,
    started_at: String,
    results: Vec<Entry<'a>>,
}

#[derive(Serialize)]
struct Harness {
    version: &'static str,
    commit: &'static str,
}

#[derive(Serialize)]
struct EngineRef<'a> {
    name: &'a str,
    version: &'a str,
    digest: &'a str,
}

#[derive(Serialize)]
struct Corpus<'a> {
    #[serde(rename = "php-src")]
    php_src: PhpSrc<'a>,
    /// The tests are part of Accord, so this is the commit of the harness.
    #[serde(skip_serializing_if = "Option::is_none")]
    community: Option<&'static str>,
}

#[derive(Serialize)]
struct PhpSrc<'a> {
    tag: &'a str,
    commit: &'a str,
    resolved_at: String,
}

#[derive(Serialize)]
struct Entry<'a> {
    test: &'a TestId,
    status: Status,
    verdict: Verdict,
    duration_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    diff: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    exit_code: Option<i32>,
}

pub fn run(args: &Args) -> Result<String> {
    let config = Config::read(&args.engine)?;
    let environment = args.test_env.as_deref().map(test_env::read).transpose()?.unwrap_or_default();
    let filters = args.filter.iter().map(|f| glob(f)).collect::<Result<Vec<_>>>()?;
    let classification = Classification::read(&args.classification)?;
    let resolved_at = utc(SystemTime::now());
    let release = resolve(&args.repo, args.php_src.as_deref(), &args.corpus_dir)?;
    let mut tests = Vec::new();
    for (source, dir) in
        [(Source::PhpSrc, &args.corpus_dir), (Source::Community, &args.community_dir)]
    {
        if args.corpus.contains(&source) {
            find_tests(source, dir, &mut tests)?;
        }
    }
    tests.retain(|t| filters.is_empty() || filters.iter().any(|f| f.is_match(&t.to_string())));
    if tests.is_empty() {
        return Err("no tests match".to_owned());
    }
    tests.sort();
    // An entry for a test that is not run is not a mistake here; `classify --check` finds those.
    let reviewed = classification.apply(&tests);
    if !reviewed.conflicts.is_empty() {
        return Err(format!("conflicting verdicts:\n{}", reviewed.conflicts.join("\n")));
    }

    let binary = match &args.binary {
        Some(binary) => binary.clone(),
        None => config.build(&args.engine, &args.engine_cache, &release.commit)?,
    };
    let ready = config.probe(&binary)?;
    let jobs = args
        .jobs
        .or_else(|| std::thread::available_parallelism().ok().map(Into::into))
        .unwrap_or(1);
    let timeout = Duration::from_secs(args.timeout);
    let options = Options { jobs, timeout, user: args.user, environment };
    eprintln!(
        "running {} tests from {} on {} ({})",
        tests.len(),
        release.tag,
        config.name,
        ready.version
    );

    let started_at = utc(SystemTime::now());
    let (total, finished) = (tests.len(), AtomicUsize::new(0));
    let live = std::io::stderr().is_terminal();
    // Sorted by ID, so the community tests come first.
    let (community, php_src): (Vec<_>, Vec<_>) =
        tests.into_iter().partition(|t| t.source() == "community");
    let mut outcomes = Vec::with_capacity(total);
    for (dir, tests) in [(&args.community_dir, community), (&args.corpus_dir, php_src)] {
        if tests.is_empty() {
            continue;
        }
        let done = accord_runner::run(&ready.engine, &options, dir, tests, |_| {
            let count = finished.fetch_add(1, Ordering::Relaxed) + 1;
            if live && (count.is_multiple_of(50) || count == total) {
                eprint!("\r{count}/{total}");
            }
        });
        outcomes.extend(done.map_err(|e| e.to_string())?);
    }
    if live {
        eprintln!();
    }

    let results = outcomes
        .iter()
        .map(|o| Entry {
            test: &o.test,
            status: o.status,
            // The runner sets a verdict only for XLEAK, which is always zend-artifact (SPEC §7).
            verdict: match o.verdict {
                Verdict::Unclassified => {
                    reviewed.verdicts.get(&o.test).copied().unwrap_or_default()
                }
                verdict => verdict,
            },
            duration_ms: o.duration_ms,
            diff: o.diff.as_deref(),
            exit_code: o.exit_code,
        })
        .collect();
    let file = ResultFile {
        harness: Harness { version: env!("CARGO_PKG_VERSION"), commit: env!("ACCORD_COMMIT") },
        engine: EngineRef { name: &config.name, version: &ready.version, digest: &ready.digest },
        corpus: Corpus {
            php_src: PhpSrc { tag: &release.tag, commit: &release.commit, resolved_at },
            community: args.corpus.contains(&Source::Community).then_some(env!("ACCORD_COMMIT")),
        },
        started_at,
        results,
    };
    write(&args.output, &file)?;
    Ok(summary(&outcomes, &config.name, &release, &args.output))
}

fn write(path: &Path, file: &ResultFile) -> Result<()> {
    let mut out = BufWriter::new(fs::File::create(path).map_err(at(path))?);
    serde_json::to_writer_pretty(&mut out, file).map_err(|e| format!("{}: {e}", path.display()))?;
    out.write_all(b"\n").and_then(|()| out.flush()).map_err(at(path))
}

/// Markdown, because the daily check puts it in a pull request.
fn summary(outcomes: &[Outcome], engine: &str, release: &Release, path: &Path) -> String {
    let mut counts: BTreeMap<Status, usize> = BTreeMap::new();
    for outcome in outcomes {
        *counts.entry(outcome.status).or_default() += 1;
    }
    let mut out = format!(
        "{engine} on {}: {} tests, written to {}\n\n",
        release.tag,
        outcomes.len(),
        path.display()
    );
    out.push_str("| Status | Tests |\n|---|--:|\n");
    for (status, count) in counts {
        let _ = writeln!(out, "| {status} | {count} |");
    }
    out.pop();
    out
}

/// Checks out the release to run: `tag`, or the newest one that the runner supports.
pub fn resolve(repo: &str, tag: Option<&str>, dir: &Path) -> Result<Release> {
    let releases = Releases::fetch(repo)?;
    let release = match tag {
        Some(tag) => releases.find(tag)?,
        None => releases.newest(),
    };
    checkout(dir, repo, &release.commit)?;
    if tag.is_some()
        || git(dir, &["rev-parse", "HEAD:run-tests.php"])?.trim() == SUPPORTED_RUN_TESTS
    {
        return Ok(release.clone());
    }
    eprintln!(
        "warning: run-tests.php changed in {}; using {SUPPORTED_TAG} until the runner supports it",
        release.tag
    );
    let release = releases.find(SUPPORTED_TAG)?;
    checkout(dir, repo, &release.commit)?;
    Ok(release.clone())
}

/// Every `.phpt` file in `root`. For php-src, those that `run-tests.php` would find (lines
/// 769-773 and 1096-1131).
pub fn find_tests(source: Source, root: &Path, tests: &mut Vec<TestId>) -> Result<()> {
    find_tests_in(source, root, "", tests)
}

fn find_tests_in(source: Source, root: &Path, dir: &str, tests: &mut Vec<TestId>) -> Result<()> {
    let (prefix, top) = match source {
        Source::PhpSrc => ("php-src", Some(["Zend", "ext", "sapi", "tests"])),
        Source::Community => ("community", None),
    };
    let path = root.join(dir);
    for entry in fs::read_dir(&path).map_err(at(&path))? {
        let entry = entry.map_err(at(&path))?;
        let name = entry.file_name();
        let Some(name) = name.to_str().filter(|n| !n.starts_with('.')) else { continue };
        let child = if dir.is_empty() { name.to_owned() } else { format!("{dir}/{name}") };
        if entry.file_type().map_err(at(&path))?.is_dir() {
            if !dir.is_empty() || top.is_none_or(|top| top.contains(&name)) {
                find_tests_in(source, root, &child, tests)?;
            }
        } else if !dir.is_empty() && name.ends_with(".phpt") {
            tests.push(format!("{prefix}:{child}").parse().map_err(|e| format!("{e}"))?);
        }
    }
    Ok(())
}

fn user(text: &str) -> Result<User> {
    let parse = |id: &str| id.parse().ok().filter(|id| *id != 0);
    let ids = text.split_once(':').and_then(|(id, group)| Some((parse(id)?, parse(group)?)));
    let (id, group) = ids.ok_or("expected two numbers other than 0, such as 1000:1000")?;
    Ok(User { id, group })
}

/// `**` matches any text, `*` and `?` do not match `/`.
pub fn glob(pattern: &str) -> Result<Regex> {
    let text = regex::escape(pattern)
        .replace(r"\*\*", ".*")
        .replace(r"\*", "[^/]*")
        .replace(r"\?", "[^/]");
    Regex::new(&format!("^{text}$")).map_err(|e| e.to_string())
}

/// `2026-12-07T00:00:00Z`
fn utc(time: SystemTime) -> String {
    let seconds = time.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    // Days to a date in the Gregorian calendar, in years that start on 1 March.
    let days = days + 719_468;
    let era = days / 146_097;
    let day_of_era = days % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    let (hour, minute, second) = (rest / 3600, rest / 60 % 60, rest % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs() {
        let matches = |pattern, id| glob(pattern).unwrap().is_match(id);
        assert!(matches("php-src:Zend/tests/**", "php-src:Zend/tests/gc/a.phpt"));
        assert!(matches("php-src:Zend/tests/gc_*.phpt", "php-src:Zend/tests/gc_1.phpt"));
        assert!(!matches("php-src:Zend/tests/*", "php-src:Zend/tests/gc/a.phpt"));
        assert!(!matches("php-src:Zend/tests/a.phpt", "php-src:Zend/tests/aXphpt"));
    }

    #[test]
    fn users() {
        assert_eq!(user("1000:100"), Ok(User { id: 1000, group: 100 }));
        for text in ["", "1000", "0:0", "1000:0", "a:b"] {
            assert!(user(text).is_err(), "{text}");
        }
    }

    #[test]
    fn times() {
        let at = |seconds| utc(UNIX_EPOCH + Duration::from_secs(seconds));
        assert_eq!(at(0), "1970-01-01T00:00:00Z");
        assert_eq!(at(951_782_399), "2000-02-28T23:59:59Z");
        assert_eq!(at(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(at(1_798_495_237), "2026-12-28T22:00:37Z");
    }
}
