//! `REDIRECTTEST`: a test that runs all tests of another directory with settings of its own, such as
//! PDO's general tests on one database (lines 2437-2492).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::time::Duration;

use accord_core::{Status, TestId};
use accord_phpt::{Sapi, Test};
use serde::Deserialize;

use crate::pool::Start;
use crate::test_run::{Extra, MAX_MEMORY, Report, Run, SkipIf, extensions, truncate};

/// Printed before the settings, because the engine may print messages first.
const MARK: &str = "accord-redirect:";

#[derive(Deserialize)]
struct Settings {
    tests: String,
    /// An empty PHP array is a list in JSON, and `getenv()` returns `false` for a missing variable.
    env: serde_json::Value,
}

/// Runs the tests one after another. `run-tests.php` reports each of them and nothing for the
/// redirecting test, but a test ID can have only one result. So this one fails if any of them does.
pub fn redirect(
    start: &Start,
    corpus: &Path,
    id: &TestId,
    test: &Test,
    mut extra: Extra,
) -> Report {
    let settings = match settings(start, id, test, &extra) {
        Ok(settings) => settings,
        Err(report) => return report,
    };
    let names = match test_files(corpus, &settings.tests) {
        Ok(names) if !names.is_empty() => names,
        Ok(_) => return failed(format!("no tests in {}", settings.tests)),
        Err(error) => return failed(format!("{}: {error}", settings.tests)),
    };
    let variables = settings.env.as_object().into_iter().flatten();
    extra.env.extend(variables.filter_map(|(n, v)| Some((n.clone(), v.as_str()?.to_owned()))));
    // Line 2470.
    extra.env.insert("REDIR_TEST_DIR".to_owned(), format!("{{ROOT}}/{}/", settings.tests));
    extra.extensions = test.extensions();
    extra.redirect = Some(id.path().into());

    let mut reports = Vec::new();
    for name in names {
        let report = match Test::read(&corpus.join(&name)) {
            Ok(test) => start.run(&name, &test, &extra),
            Err(error) => failed(error.to_string()),
        };
        reports.push((name, report));
    }
    combine(&reports)
}

fn failed(note: String) -> Report {
    Report::without_run(Status::HarnessError, note)
}

/// Asks the engine for the array that the section returns.
fn settings(start: &Start, id: &TestId, test: &Test, extra: &Extra) -> Result<Settings, Report> {
    let base_ini = extensions(start.engine, test, extra)
        .map_err(|note| Report::without_run(Status::MissingCapability, note))?;
    let sandbox = start.sandbox(id.path(), false, None).map_err(failed)?;
    let run = Run {
        engine: start.engine,
        options: start.options,
        sandbox: &sandbox,
        name: Path::new(id.path()).file_name().expect("test IDs end with a file name"),
        extra,
        sapi: Sapi::Cli,
        program: &start.engine.binary,
        base_ini,
        max_memory: MAX_MEMORY,
    };
    let env = run.environment(test);
    if let Some(code) = test.non_empty("SKIPIF") {
        match run.skip_if(code, &env).map_err(failed)? {
            SkipIf::Skip(reason) => return Err(Report::without_run(Status::Skip, reason)),
            SkipIf::Invalid(output) => {
                return Err(failed(truncate(format!("invalid output from SKIPIF: {output}"))));
            }
            SkipIf::Run | SkipIf::ExpectFailure => {}
        }
    }
    // `run-tests.php` evaluates the section itself, so `__DIR__` is the root of the corpus.
    let section = test.get("REDIRECTTEST").unwrap_or_default();
    let section = String::from_utf8_lossy(section).replace("__DIR__", "getenv('TEST_PHP_SRCDIR')");
    let code = format!(
        "<?php\n$accord = (function () {{\n{section}\n}})();\necho '{MARK}', json_encode(['tests' => \
         $accord['TESTS'] ?? '', 'env' => $accord['ENV'] ?? []], JSON_UNESCAPED_SLASHES);\n"
    );
    let output = run.helper("redirect.php", code.as_bytes(), &env, false).map_err(failed)?;
    let output = String::from_utf8_lossy(&output).into_owned();
    let settings = output.rsplit_once(MARK).map(|(_, json)| serde_json::from_str(json));
    let Some(Ok(mut settings)) = settings else {
        return Err(failed(truncate(format!("cannot read the settings: {output}"))));
    };
    let Settings { tests, .. } = &mut settings;
    // The runner hides the temporary directory in all output.
    *tests = tests.trim_start_matches("{ROOT}").trim_matches('/').to_owned();
    Ok(settings)
}

/// The paths of the tests in a directory of the corpus, sorted.
fn test_files(corpus: &Path, dir: &str) -> std::io::Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(corpus.join(dir))? {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(|name| format!("{dir}/{name}")) else {
            continue;
        };
        if entry.file_type()?.is_dir() {
            names.extend(test_files(corpus, &name)?);
        } else if name.ends_with(".phpt") {
            names.insert(name);
        }
    }
    Ok(names)
}

fn combine(reports: &[(String, Report)]) -> Report {
    let duration = reports.iter().map(|(_, r)| r.duration).sum::<Duration>();
    let good = [Status::Pass, Status::Skip, Status::MissingCapability, Status::Xfail];
    let bad: Vec<_> = reports.iter().filter(|(_, r)| !good.contains(&r.status)).collect();
    if let Some((_, first)) = bad.first() {
        let list = bad.iter().map(|(name, report)| {
            format!("{name}: {}\n{}\n", report.status, report.note.as_deref().unwrap_or_default())
        });
        let mut counts = BTreeMap::<Status, usize>::new();
        for (_, report) in reports {
            *counts.entry(report.status).or_default() += 1;
        }
        let counts: Vec<_> = counts.iter().map(|(status, n)| format!("{n} {status}")).collect();
        let note = truncate(format!("{}\n{}", counts.join(", "), list.collect::<String>()));
        return Report {
            status: first.status,
            duration,
            note: Some(note),
            exit_code: first.exit_code,
        };
    }
    let passed = reports.iter().any(|(_, r)| r.status == Status::Pass);
    let note = reports.first().and_then(|(_, r)| r.note.clone()).filter(|_| !passed);
    let status = if passed { Status::Pass } else { Status::Skip };
    Report { status, duration, note, exit_code: None }
}
