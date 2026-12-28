use std::fs;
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
    let output = accord(&["run", "--engine", "engines/zend/engine.toml", "-o", "results.json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("planned for M1"));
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
