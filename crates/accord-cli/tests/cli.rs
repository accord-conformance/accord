use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

fn accord(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_accord")).args(args).output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn help_lists_every_command() {
    let output = accord(&["--help"]);
    assert!(output.status.success());
    for name in ["run", "compare", "expect", "classify", "report", "corpus-update"] {
        assert!(text(&output.stdout).contains(&format!("\n  {name} ")), "{name}");
    }
}

#[test]
fn planned_commands_fail_clearly() {
    let output = accord(&["report", "a.json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("planned for M5"));
}

/// A small repository that stands in for php-src.
struct Upstream {
    dir: TempDir,
}

impl Upstream {
    fn new() -> Self {
        let upstream = Self { dir: tempfile::tempdir().unwrap() };
        upstream.git(&["init", "-q"]);
        upstream.git(&["config", "uploadpack.allowAnySHA1InWant", "true"]);
        upstream.git(&["config", "uploadpack.allowFilter", "true"]);
        upstream
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(self.dir.path())
            .args(["-c", "user.name=t", "-c", "user.email=t@example.org"])
            .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", text(&output.stderr));
        text(&output.stdout).trim().to_owned()
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    /// Commits and tags the working tree, and returns the commit.
    fn release(&self, tag: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", tag]);
        self.git(&["tag", "-a", "-m", tag, tag]);
        self.git(&["rev-parse", "HEAD"])
    }

    fn check(&self, work: &Path) -> Output {
        let path = |name| work.join(name).to_str().unwrap().to_owned();
        accord(&[
            "corpus-update",
            "--repo",
            &format!("file://{}", self.dir.path().display()),
            "--record",
            &path("php-src.toml"),
            "--reports",
            &path("reports"),
            "--summary",
            &path("summary.md"),
        ])
    }
}

fn record(work: &Path, tag: &str, commit: &str) -> String {
    let text = format!("# note\ntag = \"{tag}\"\ncommit = \"{commit}\"\n");
    fs::write(work.join("php-src.toml"), &text).unwrap();
    text
}

#[test]
fn corpus_update_reports_a_new_release_once() {
    let upstream = Upstream::new();
    upstream.write("run-tests.php", "1");
    upstream.write("Zend/tests/same.phpt", "1");
    upstream.write("Zend/tests/gc/edited.phpt", "1");
    upstream.write("ext/standard/tests/gone.phpt", "1");
    let old = upstream.release("php-8.6.0");
    let work = tempfile::tempdir().unwrap();
    let before = record(work.path(), "php-8.6.0", &old);

    // A release candidate is not a release.
    upstream.release("php-8.6.1RC1");
    let output = upstream.check(work.path());
    assert!(text(&output.stdout).starts_with("up to date"), "{}", text(&output.stderr));
    assert_eq!(fs::read_to_string(work.path().join("php-src.toml")).unwrap(), before);
    assert!(!work.path().join("reports").exists());

    upstream.write("run-tests.php", "2");
    upstream.write("Zend/tests/gc/edited.phpt", "2");
    upstream.write("Zend/tests/new.phpt", "new");
    upstream.write("Zend/zend.c", "not a test");
    fs::remove_file(upstream.dir.path().join("ext/standard/tests/gone.phpt")).unwrap();
    let new = upstream.release("php-8.6.1");
    let output = upstream.check(work.path());
    assert!(output.status.success(), "{}", text(&output.stderr));

    let updated = fs::read_to_string(work.path().join("php-src.toml")).unwrap();
    assert_eq!(updated, format!("# note\ntag = \"php-8.6.1\"\ncommit = \"{new}\"\n"));
    let report = fs::read_to_string(work.path().join("reports/php-8.6.1.md")).unwrap();
    assert!(
        report.contains("has 3 tests: 1 new and 1 changed since php-8.6.0. 1 were removed."),
        "{report}"
    );
    assert!(report.contains("`run-tests.php` changed"));
    assert!(report.contains("| `Zend/tests/gc` | 0 | 1 | 0 |"));
    assert!(report.ends_with(
        "\n## New\n\n- `php-src:Zend/tests/new.phpt`\n\
         \n## Changed\n\n- `php-src:Zend/tests/gc/edited.phpt`\n\
         \n## Removed\n\n- `php-src:ext/standard/tests/gone.phpt`\n"
    ));
    let summary = fs::read_to_string(work.path().join("summary.md")).unwrap();
    assert!(report.contains(&summary) && !summary.contains("new.phpt"));

    let output = upstream.check(work.path());
    assert!(text(&output.stdout).starts_with("up to date"));
}

#[test]
fn corpus_update_stops_when_a_recorded_tag_moved() {
    let upstream = Upstream::new();
    upstream.release("php-8.6.0");
    let work = tempfile::tempdir().unwrap();
    let before = record(work.path(), "php-8.6.0", &"0".repeat(40));
    let output = upstream.check(work.path());
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("php-8.6.0 moved from"));
    assert_eq!(fs::read_to_string(work.path().join("php-src.toml")).unwrap(), before);
}

const ENGINE: &str = r#"#!/bin/sh
case "$1" in
    -v) echo "Fake 1.2 (cli) (built: today)"; exit ;;
    -m) printf '[PHP Modules]\nCore\nstandard\n'; exit ;;
esac
while [ "$1" = -d ]; do shift 2; done
. "$2"
"#;

/// Writes an engine whose build script copies a shell script, and returns its engine.toml.
fn fake_engine(work: &Path, repo: &str) -> String {
    let engine = work.join("engine.toml");
    let source =
        format!("build = {{ repo = \"{repo}\", rev = \"corpus\", script = \"build.sh\" }}");
    let config = format!(
        "name = \"fake\"\nhomepage = \"https://example.org\"\nphp_version = \"8.6\"\n[source]\n{source}\n\
         [run]\nbinary = \"fake\"\nini_flag = \"-d\"\nsapis = [\"cli\"]\n[probe]\nextensions = \"fake -m\"\n"
    );
    fs::write(&engine, config).unwrap();
    let script = "#!/bin/sh\nset -e\nmkdir -p \"$ACCORD_OUT\"\ncp engine \"$ACCORD_OUT/fake\"\nchmod +x \"$ACCORD_OUT/fake\"\n";
    let path = work.join("build.sh");
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, Permissions::from_mode(0o755)).unwrap();
    engine.to_str().unwrap().to_owned()
}

#[test]
fn run_writes_a_valid_result_file() {
    let upstream = Upstream::new();
    upstream.write("run-tests.php", "the runner does not know this version");
    upstream.write("Zend/tests/b/fail.phpt", "--TEST--\n--FILE--\necho a\n--EXPECT--\nb\n");
    upstream.write("Zend/tests/a.phpt", "--TEST--\n--FILE--\necho a\n--EXPECT--\na\n");
    upstream.write("Zend/tests/.hidden.phpt", "");
    upstream.write("other/tests/c.phpt", "");
    upstream.write("engine", ENGINE);
    let commit = upstream.release("php-8.6.1");
    upstream.release("php-8.6.2");

    let work = tempfile::tempdir().unwrap();
    // Engine sources must have an https URL, so git reads the local repository in its place.
    let engine = fake_engine(work.path(), "https://example.org/fake");
    let repo = format!("file://{}", upstream.dir.path().display());
    let path = |name: &str| work.path().join(name).to_str().unwrap().to_owned();
    let run = |extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_accord"))
            .args(["run", "--engine", &engine, "--repo", &repo, "--output", &path("results.json")])
            .args(["--corpus-dir", &path("php-src"), "--engine-cache", &path("cache")])
            .args(["--classification", &path("classification")])
            .args(["--community-dir", &path("community")])
            .args(extra)
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", format!("url.{repo}.insteadOf"))
            .env("GIT_CONFIG_VALUE_0", "https://example.org/fake")
            .output()
            .unwrap()
    };
    let entry = "[[entry]]\nmatch = \"php-src:Zend/tests/b/*.phpt\"\n\
                 verdict = \"zend-artifact\"\nrationale = \"r\"\n";
    fs::create_dir(path("classification")).unwrap();
    fs::write(path("classification/x.toml"), entry).unwrap();
    fs::create_dir_all(path("community/math")).unwrap();
    fs::write(path("community/README.md"), "not a test").unwrap();
    fs::write(path("community/math/c.phpt"), "--TEST--\n--FILE--\necho a\n--EXPECT--\na\n")
        .unwrap();
    let output = run(&[]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(text(&output.stderr).contains("run-tests.php changed in php-8.6.2; using php-8.6.1"));
    assert!(text(&output.stdout).contains("| pass | 2 |\n| fail | 1 |"));

    let json = fs::read_to_string(work.path().join("results.json")).unwrap();
    accord_core::validate_json(accord_core::Format::Result, &json).unwrap();
    let result: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(result["engine"]["version"], "Fake 1.2");
    assert_eq!(result["corpus"]["php-src"]["commit"], commit.as_str());
    let tests: Vec<_> = result["results"].as_array().unwrap().iter().map(|r| &r["test"]).collect();
    assert_eq!(
        tests,
        ["community:math/c.phpt", "php-src:Zend/tests/a.phpt", "php-src:Zend/tests/b/fail.phpt"]
    );
    assert_eq!(result["corpus"]["community"], result["harness"]["commit"]);

    assert_eq!(result["results"][1]["verdict"], "unclassified");
    assert_eq!(result["results"][2]["verdict"], "zend-artifact");

    // The engine is already built, and a release can be chosen.
    let output = run(&["--php-src", "php-8.6.1", "--filter", "php-src:Zend/tests/*"]);
    assert!(
        text(&output.stdout).starts_with("fake on php-8.6.1: 1 tests"),
        "{}",
        text(&output.stderr)
    );
    assert!(!text(&output.stderr).contains("building"));

    let output = run(&["--corpus", "php-src"]);
    assert!(text(&output.stdout).contains(": 2 tests"), "{}", text(&output.stderr));
    let json = fs::read_to_string(work.path().join("results.json")).unwrap();
    assert!(!json.contains("community"));
}

/// Writes a result file with these tests, given as `name status`.
fn results(work: &Path, name: &str, engine: &str, tests: &[&str]) -> String {
    let entries: Vec<_> = tests
        .iter()
        .map(|t| t.split_once(' ').unwrap())
        .map(|(test, status)| {
            serde_json::json!({
                "test": format!("php-src:Zend/tests/{test}.phpt"), "status": status,
                "verdict": "unclassified", "duration_ms": 1, "diff": "", "exit_code": 0,
            })
        })
        .collect();
    let commit = "0".repeat(40);
    let time = "2026-12-29T00:00:00Z";
    let file = serde_json::json!({
        "harness": {"version": "0.1.0", "commit": commit},
        "engine": {"name": engine, "version": "1", "digest": format!("sha256:{}", "0".repeat(64))},
        "corpus": {"php-src": {"tag": "php-8.6.1", "commit": commit, "resolved_at": time}},
        "started_at": time,
        "results": entries,
    });
    let path = work.join(name);
    fs::write(&path, file.to_string()).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn compare_lists_every_difference() {
    let work = tempfile::tempdir().unwrap();
    let a = results(work.path(), "a", "one", &["a pass", "b pass", "c fail", "gone pass"]);
    let b = results(work.path(), "b", "two", &["a pass", "b crash", "c pass", "new skip"]);
    let output = accord(&["compare", &a, &b]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "- A: one (1) on php-8.6.1, 4 tests\n- B: two (1) on php-8.6.1, 4 tests\n\n\
         1 tests have the same status and 2 differ.\n\n\
         | A | B | Tests |\n|---|---|--:|\n| pass | crash | 1 |\n| fail | pass | 1 |\n\n\
         ## pass → crash\n\n- `php-src:Zend/tests/b.phpt`\n\n\
         ## fail → pass\n\n- `php-src:Zend/tests/c.phpt`\n\n\
         ## Only in A\n\n- `php-src:Zend/tests/gone.phpt`\n\n\
         ## Only in B\n\n- `php-src:Zend/tests/new.phpt`\n"
    );
}

#[test]
fn classify_lists_candidates_with_their_results() {
    let upstream = Upstream::new();
    upstream.write("run-tests.php", "1");
    let test = |extra: &str| format!("--TEST--\nt\n{extra}\n--EXPECT--\n");
    upstream.write("Zend/tests/gc/a.phpt", &test("--FILE--\ngc_status(); memory_get_usage();"));
    upstream.write("Zend/tests/plain.phpt", &test("--FILE--"));
    upstream.write("ext/x/tests/b.phpt", &test("--INI--\nopcache.jit=1|2\n--FILE--"));
    upstream.write("ext/x/tests/bad.phpt", "");
    upstream.release("php-8.6.1");
    let work = tempfile::tempdir().unwrap();
    let path = |name: &str| work.path().join(name).to_str().unwrap().to_owned();
    let run = results(work.path(), "r", "one", &["gc/a pass"]);
    let repo = format!("file://{}", upstream.dir.path().display());
    fs::create_dir(path("verdicts")).unwrap();
    fs::create_dir_all(path("community/x")).unwrap();
    fs::write(path("community/x/c.phpt"), test("--FILE--\ngc_status();")).unwrap();
    let classify = |extra: &[&str]| {
        let mut args = vec!["classify", "--repo", &repo, "--php-src", "php-8.6.1"];
        let (dir, verdicts) = (path("php-src"), path("verdicts"));
        let community = path("community");
        args.extend(["--corpus-dir", &dir, "--classification", &verdicts]);
        args.extend(["--community-dir", &community]);
        args.extend(extra);
        accord(&args)
    };

    let output = classify(&["--candidates", "--from", &run]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    let list = text(&output.stdout);
    let link = "https://github.com/php/php-src/blob/php-8.6.1";
    for part in [
        "\n2 of 4 tests match a heuristic".to_owned(),
        "\n| `gc_status` | 1 | 1 |\n".to_owned(),
        format!(
            "\n## Zend/tests/gc (1)\n\n| Test | Matched | one |\n|---|---|---|\n\
             | [a.phpt]({link}/Zend/tests/gc/a.phpt) | `memory_get_usage`, `gc_status` | pass |\n"
        ),
        format!("| [tests/b.phpt]({link}/ext/x/tests/b.phpt) | `opcache.jit=1\\|2` | not run |\n"),
        "- `php-src:ext/x/tests/bad.phpt`: empty test\n".to_owned(),
    ] {
        assert!(list.contains(&part), "{part}\nnot in\n{list}");
    }

    let output = classify(&["--candidates", "--filter", "php-src:Zend/**", "-o", &path("list.md")]);
    assert!(text(&output.stdout).ends_with(": 1 candidates in 2 tests\n"));
    assert!(!fs::read_to_string(path("list.md")).unwrap().contains("ext/x"));

    // A reviewed test is no longer a candidate, whatever its verdict is.
    let write = |test: &str| {
        let entry = format!(
            "[[entry]]\nmatch = \"php-src:{test}\"\nverdict = \"normative\"\nrationale = \"r\"\n"
        );
        fs::write(path("verdicts/a.toml"), entry).unwrap();
    };
    write("Zend/tests/gc/a.phpt");
    let list = text(&classify(&["--candidates"]).stdout);
    assert!(list.contains("\n1 of 4 tests match") && !list.contains("gc/a.phpt"), "{list}");
    let output = classify(&["--check"]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "1 of 5 tests in php-8.6.1 and Accord's own have a reviewed verdict\n"
    );
    // Community tests are no candidates, but can have a verdict.
    let entry =
        "[[entry]]\nmatch = \"community:x/*.phpt\"\nverdict = \"normative\"\nrationale = \"r\"\n";
    fs::write(path("verdicts/b.toml"), entry).unwrap();
    let output = classify(&["--check"]);
    assert!(text(&output.stdout).starts_with("2 of 5 tests"), "{}", text(&output.stderr));
    write("Zend/tests/typo.phpt");
    let output = classify(&["--check"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text(&output.stderr)
            .contains("match no test in php-8.6.1:\n- `php-src:Zend/tests/typo.phpt`")
    );
}

const EXPECTED: &str = r#"# About this file.

[[fail]]
test = "php-src:Zend/tests/fixed.phpt"
reason = "old"

[[fail]]
test = "php-src:Zend/tests/known.phpt"
reason = "a reason"
issue = "https://example.org/1"

[[fail]]
test = "php-src:Zend/tests/not_run.phpt"
reason = "kept"
"#;

#[test]
fn expect_updates_and_keeps_what_people_wrote() {
    let work = tempfile::tempdir().unwrap();
    let file = work.path().join("expected.toml");
    fs::write(&file, EXPECTED).unwrap();
    let name = file.to_str().unwrap();
    // `unstable` fails in one of two runs.
    let one = ["fixed pass", "known fail", "new timeout", "unstable pass", "x skip"];
    let two = ["fixed skip", "known pass", "new timeout", "unstable crash", "x xpass"];
    let one = results(work.path(), "1", "e", &one);
    let two = results(work.path(), "2", "e", &two);
    let update = || accord(&["expect", "--from", &one, "--from", &two, "--file", name]);

    let output = update();
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(text(&output.stdout).ends_with(": 4 tests, 2 added, 1 removed\n"));
    let entry =
        |test, rest| format!("\n[[fail]]\ntest = \"php-src:Zend/tests/{test}.phpt\"\n{rest}");
    let written = fs::read_to_string(&file).unwrap();
    assert_eq!(
        written,
        [
            "# About this file.\n".to_owned(),
            entry("known", "reason = \"a reason\"\nissue = \"https://example.org/1\"\n"),
            entry("new", "reason = \"not examined yet (timeout)\"\n"),
            entry("not_run", "reason = \"kept\"\n"),
            entry("unstable", "reason = \"not examined yet (crash)\"\n"),
        ]
        .concat()
    );
    update();
    assert_eq!(fs::read_to_string(&file).unwrap(), written);
}

#[test]
fn expect_check_is_the_gate() {
    let work = tempfile::tempdir().unwrap();
    let file = work.path().join("expected.toml");
    fs::write(&file, EXPECTED).unwrap();
    let check = |tests: &[&str], extra: &[&str]| {
        let from = results(work.path(), "r", "e", tests);
        let file = file.to_str().unwrap();
        let args = ["expect", "--check", "--from", &from, "--file", file];
        accord(&[&args, extra].concat())
    };
    assert!(check(&["known crash", "other skip"], &["--strict"]).status.success());

    let stale = check(&["fixed pass", "known fail"], &[]);
    assert!(stale.status.success());
    let stale = text(&stale.stdout);
    assert!(stale.contains("Stale expectations:\n\n- `php-src:Zend/tests/fixed.phpt`"), "{stale}");
    assert!(!check(&["fixed pass", "known fail"], &["--strict"]).status.success());

    for status in ["fail", "crash", "timeout", "harness-error"] {
        let output = check(&[&format!("new {status}")], &[]);
        assert_eq!(output.status.code(), Some(1));
        let message = text(&output.stderr);
        let line = format!("Unexpected failures:\n\n- `php-src:Zend/tests/new.phpt`: {status}\n");
        assert!(message.contains(&line), "{message}");
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), EXPECTED);
}
