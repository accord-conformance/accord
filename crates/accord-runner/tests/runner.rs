//! Runs tests on a stand-in engine: a shell script that ignores its options and runs the
//! test file as shell code.

use std::collections::BTreeSet;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use accord_core::{Status, Verdict};
use accord_runner::{Engine, Options, Outcome, run};
use tempfile::TempDir;

const ENGINE: &str = r#"#!/bin/sh
ini=
while [ $# -gt 0 ]; do
    case "$1" in
        -d) ini="$ini $2"; shift 2 ;;
        -f) file=$2; shift 2; break ;;
    esac
done
[ "$1" = -- ] && shift
export ini
. "$file"
"#;

struct Corpus(TempDir);

impl Corpus {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    fn add(&self, name: &str, content: &str) {
        let path = self.0.path().join("corpus/Zend/tests").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn run(&self, names: &[&str]) -> Vec<Outcome> {
        let binary = self.0.path().join("engine");
        fs::write(&binary, ENGINE).unwrap();
        fs::set_permissions(&binary, Permissions::from_mode(0o755)).unwrap();
        let extensions = BTreeSet::from(["standard".to_owned()]);
        let engine = Engine { binary, args: vec![], ini_flag: "-d".to_owned(), extensions };
        let options = Options { jobs: 4, timeout: Duration::from_secs(2), user: None };
        let ids =
            names.iter().map(|n| format!("php-src:Zend/tests/{n}").parse().unwrap()).collect();
        run(&engine, &options, &self.0.path().join("corpus"), ids, |_| {}).unwrap()
    }
}

/// Runs one test and returns its outcome.
fn one(sections: &str) -> Outcome {
    let corpus = Corpus::new();
    corpus.add("a.phpt", &format!("--TEST--\nname\n{sections}"));
    corpus.add("helper.inc", "echo helper\n");
    corpus.run(&["a.phpt"]).remove(0)
}

#[test]
fn statuses() {
    for (sections, status) in [
        ("--FILE--\necho 12\n--EXPECTF--\n%d\n", Status::Pass),
        ("--FILE--\necho a\n--EXPECT--\nb\n", Status::Fail),
        ("--FILE--\necho a\n--EXPECT--\nb\n--XFAIL--\nknown\n", Status::Xfail),
        ("--FILE--\necho a\n--EXPECT--\na\n--XFAIL--\nknown\n", Status::Xpass),
        ("--SKIPIF--\necho xfail\n--FILE--\necho a\n--EXPECT--\nb\n", Status::Xfail),
        ("--SKIPIF--\necho skip no\n--FILE--\n--EXPECT--\n", Status::Skip),
        ("--SKIPIF--\necho oops\n--FILE--\n--EXPECT--\n", Status::HarnessError),
        ("--EXTENSIONS--\nstandard\nzip\n--FILE--\n--EXPECT--\n", Status::MissingCapability),
        ("--INI--\na={ENV:ACCORD_NOT_SET}\n--FILE--\n--EXPECT--\n", Status::Skip),
        ("--CGI--\n--FILE--\n--EXPECT--\n", Status::Unsupported),
        ("--FILE--\n--EXPECTREGEX--\n(a\n", Status::HarnessError),
        ("--FILE--\necho a\n--EXPECT--\na\n--CLEAN--\necho left\n", Status::HarnessError),
        ("--FILE--\nsleep 20\n--EXPECT--\n", Status::Timeout),
        ("--FILE--\nkill -SEGV $$\n--EXPECT--\n", Status::Crash),
        ("--FILE--\nkill -SEGV $$\n--EXPECT--\nTermsig=11\n", Status::Pass),
        ("--FILE_EXTERNAL--\nhelper.inc\n--EXPECT--\nhelper\n", Status::Pass),
        ("--NOPE--\n", Status::HarnessError),
    ] {
        let outcome = one(sections);
        assert_eq!(outcome.status, status, "{sections}\n{outcome:?}");
    }
}

#[test]
fn input_arguments_ini_and_environment() {
    for (sections, output) in [
        ("--STDIN--\nx\n--FILE--\ncat\n", "x"),
        ("--ARGS--\n--a 'b c' $((1+1))\n--FILE--\nprintf '%s,' \"$@\"\n", "--a,b c,2,"),
        ("--ENV--\nA=1=2\nTZ=X\n--FILE--\necho $A $TZ $LC_ALL $HOME_LEAK\n", "1=2 X C"),
        (
            "--INI--\nprecision=17\n--FILE--\necho $ini | tr ' ' '\\n' | grep ^precision\n",
            "precision=17",
        ),
        ("--CAPTURE_STDIO--\nSTDERR\n--FILE--\necho o; echo e >&2\n", "e"),
        (
            "--FILE--\n. ./Zend/tests/helper.inc; cd $(dirname $file); . ./helper.inc\n",
            "helper\nhelper",
        ),
        ("--FILE--\nbasename $file; ls $(dirname $file)\n", "a.php\na.php\nhelper.inc"),
    ] {
        let outcome = one(&format!("{sections}--EXPECT--\n{output}\n"));
        assert_eq!(outcome.status, Status::Pass, "{sections}\n{outcome:?}");
    }
}

#[test]
fn a_failure_has_a_diff_and_an_exit_code() {
    let outcome = one("--FILE--\necho a; exit 3\n--EXPECT--\nb\n");
    assert_eq!(outcome.exit_code, Some(3));
    assert!(outcome.diff.unwrap().ends_with("-b\n+a\n"));
}

#[test]
fn a_diff_has_no_temporary_paths() {
    let outcome = one("--FILE--\necho $file $TMPDIR\n--EXPECT--\n");
    assert!(outcome.diff.unwrap().ends_with("+{ROOT}/Zend/tests/a.php {TMP}\n"));
    let outcome = one("--SKIPIF--\necho oops $TMPDIR\n--FILE--\n--EXPECT--\n");
    assert_eq!(outcome.diff.unwrap(), "invalid output from SKIPIF: oops {TMP}");
}

#[test]
fn leak_tests_are_zend_artifacts() {
    let outcome = one("--FILE--\necho a\n--EXPECT--\na\n--XLEAK--\nknown\n");
    assert_eq!((outcome.status, outcome.verdict), (Status::Pass, Verdict::ZendArtifact));
}

#[test]
fn a_flaky_test_gets_one_retry_in_a_fresh_directory() {
    let corpus = Corpus::new();
    let marker = corpus.0.path().join("marker");
    let count = format!(
        "echo x >> {m}; wc -l < {m} | tr -d ' '; ls | wc -l | tr -d ' '",
        m = marker.display()
    );
    corpus.add(
        "a.phpt",
        &format!("--TEST--\n--FLAKY--\n--FILE--\ntouch new; {count}\n--EXPECT--\n2\n2\n"),
    );
    assert_eq!(corpus.run(&["a.phpt"])[0].status, Status::Pass);
}

#[test]
fn a_terminated_test_gets_one_retry() {
    let corpus = Corpus::new();
    let marker = corpus.0.path().join("marker");
    let file = format!("[ -e {m} ] || {{ touch {m}; kill $$; }}; echo a", m = marker.display());
    corpus.add("a.phpt", &format!("--TEST--\n--FILE--\n{file}\n--EXPECT--\na\n"));
    assert_eq!(corpus.run(&["a.phpt"])[0].status, Status::Pass);
}

#[test]
fn conflicting_tests_do_not_overlap_and_outcomes_are_sorted() {
    let corpus = Corpus::new();
    let lock = corpus.0.path().join("lock");
    let body = format!("mkdir {l} && sleep 0.05 && rmdir {l} && echo ok", l = lock.display());
    let names = ["d.phpt", "b.phpt", "c.phpt", "a.phpt"];
    for name in names {
        corpus
            .add(name, &format!("--TEST--\n--CONFLICTS--\nk\n--FILE--\n{body}\n--EXPECT--\nok\n"));
    }
    let outcomes = corpus.run(&names);
    assert!(outcomes.iter().all(|o| o.status == Status::Pass), "{outcomes:?}");
    assert!(outcomes.is_sorted_by(|a, b| a.test < b.test));
}

#[test]
fn memory_is_limited() {
    for sections in ["--FILE--\nulimit -d\n", "--ARGS--\na\n--FILE--\nulimit -d\n"] {
        let outcome = one(&format!("{sections}--EXPECT--\n3145728\n"));
        assert_eq!(outcome.status, Status::Pass, "{outcome:?}");
    }
}
