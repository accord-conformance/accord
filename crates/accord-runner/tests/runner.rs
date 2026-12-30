//! Runs tests on a stand-in engine: a shell script that ignores its options and runs the
//! test file as shell code.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use accord_core::{Status, Verdict};
use accord_runner::{Engine, Matching, Options, Outcome, TestEnv, run};
use tempfile::TempDir;

const ENGINE: &str = r#"#!/bin/sh
ini=
program=$0
case "$1" in -C|-qIb) program="$program $1"; shift ;; esac
while [ $# -gt 0 ]; do
    case "$1" in
        -d) ini="$ini $2"; shift 2 ;;
        -rr|-q) shift ;;
        -f) file=$2; shift 2; break ;;
        *) file=$1; shift; break ;;
    esac
done
[ "$1" = -- ] && shift
export ini
# The harness wraps a REDIRECTTEST in PHP code. Its lines for this engine have a mark.
case "$file" in *.redirect.php) sed -n 's/^#sh //p' "$file" > "$file.sh"; file=$file.sh ;; esac
. "$file"
"#;

/// The flag says whether the engine has the CGI program and phpdbg.
struct Corpus(TempDir, bool);

fn variables(text: &str) -> BTreeMap<String, String> {
    let split = |v: &str| v.split_once('=').map(|(n, v)| (n.to_owned(), v.to_owned())).unwrap();
    text.split(' ').map(split).collect()
}

impl Corpus {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap(), true)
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
        let mut programs = ["cgi", "phpdbg"].map(|name| {
            let path = self.0.path().join(name);
            fs::copy(&binary, &path).unwrap();
            Some(path)
        });
        if !self.1 {
            programs = [None, None];
        }
        let [cgi, phpdbg] = programs;
        let engine = Engine {
            binary,
            cgi,
            phpdbg,
            args: vec![],
            ini_flag: "-d".to_owned(),
            extensions,
            extension_dir: Some(self.0.path().to_owned()),
        };
        let environment = TestEnv {
            all: variables("A=all B=all"),
            matching: vec![Matching {
                pattern: "/b".parse().unwrap(),
                env: variables("B={PWD}"),
                files: vec!["server.pid".to_owned()],
            }],
        };
        let options = Options { jobs: 4, timeout: Duration::from_secs(2), user: None, environment };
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
fn web_requests() {
    let headers = "printf 'X-A: 1\r\nX-B: 2\r\n\r\n'\n";
    for (sections, status) in [
        (
            "--GET--\na=1\n--FILE--\necho; echo; echo $QUERY_STRING $program | sed 's,/.*/,,'\n--EXPECT--\na=1 cgi -C\n",
            Status::Pass,
        ),
        (
            "--POST--\na=1\n--FILE--\necho; echo; cat; echo $CONTENT_LENGTH\n--EXPECT--\na=13\n",
            Status::Pass,
        ),
        ("--SKIPIF--\necho skip $program\n--CGI--\n--FILE--\n--EXPECT--\n", Status::Skip),
        (
            &format!(
                "--CGI--\n--FILE--\n{headers}echo a\n--EXPECTHEADERS--\nX-B: 2\n--EXPECT--\na\n"
            ),
            Status::Pass,
        ),
        (
            &format!(
                "--CGI--\n--FILE--\n{headers}echo a\n--EXPECTHEADERS--\nX-B: 3\n--EXPECT--\na\n"
            ),
            Status::Fail,
        ),
    ] {
        let outcome = one(sections);
        assert_eq!(outcome.status, status, "{sections}\n{outcome:?}");
    }
    let headers = one(&format!(
        "--CGI--\n--FILE--\n{headers}echo a\n--EXPECTHEADERS--\nX-B: 3\n--EXPECT--\na\n"
    ));
    assert!(headers.diff.unwrap().ends_with("-X-B: 3\n+X-B: 2\n"));
}

#[test]
fn phpdbg_reads_its_commands() {
    let outcome = one(
        "--PHPDBG--\nr\nq\n--FILE--\necho $program | sed 's,/.*/,,'; cat\n--EXPECT--\nphpdbg -qIb\nr\nq\n",
    );
    assert_eq!(outcome.status, Status::Pass, "{outcome:?}");
}

#[test]
fn an_engine_can_lack_programs() {
    let corpus = Corpus(tempfile::tempdir().unwrap(), false);
    corpus.add("a.phpt", "--TEST--\n--CGI--\n--FILE--\n--EXPECT--\n");
    corpus.add("b.phpt", "--TEST--\n--PHPDBG--\nq\n--EXPECT--\n");
    let outcomes = corpus.run(&["a.phpt", "b.phpt"]);
    let notes: Vec<_> = outcomes.iter().map(|o| (o.status, o.diff.as_deref().unwrap())).collect();
    let missing = Status::MissingCapability;
    assert_eq!(notes, [(missing, "missing SAPI: cgi"), (missing, "missing SAPI: phpdbg")]);
}

#[test]
fn an_extension_in_the_extension_directory_is_loaded() {
    let corpus = Corpus::new();
    fs::write(corpus.0.path().join("zip.so"), "").unwrap();
    let file = "echo $ini | tr ' ' '\\n' | head -n 1 | sed 's,/.*/,,'";
    corpus.add(
        "a.phpt",
        &format!("--TEST--\n--EXTENSIONS--\nzip\n--FILE--\n{file}\n--EXPECT--\nextension=zip.so\n"),
    );
    let outcome = corpus.run(&["a.phpt"]).remove(0);
    assert_eq!(outcome.status, Status::Pass, "{outcome:?}");
}

#[test]
fn a_run_can_set_variables_for_all_tests_and_for_some() {
    let corpus = Corpus::new();
    corpus.add("a.phpt", "--TEST--\n--ENV--\nA=own\n--FILE--\necho $A $B\n--EXPECT--\nown all\n");
    corpus
        .add("b.phpt", "--TEST--\n--FILE--\necho $A; ls $B\n--EXPECT--\nall\nb.php\nserver.pid\n");
    let outcomes = corpus.run(&["a.phpt", "b.phpt"]);
    assert!(outcomes.iter().all(|o| o.status == Status::Pass), "{outcomes:?}");
}

#[test]
fn a_redirect_runs_the_tests_of_a_directory() {
    let settings =
        r#"{"tests":"{ROOT}/Zend/tests/shared","env":{"C":"c","D":false}}"#.replace('"', "\\\"");
    let redirect = format!("--TEST--\n--REDIRECTTEST--\n#sh echo \"accord-redirect:{settings}\"\n");
    let corpus = Corpus::new();
    corpus.add("own/r.phpt", &redirect);
    corpus.add(
        "shared/1.phpt",
        "--TEST--\n--FILE--\necho $C $D; ls $REDIR_TEST_DIR\n--EXPECT--\nc\n1.php\n",
    );
    corpus.add("shared/2.phpt", "--TEST--\n--SKIPIF--\necho skip no\n--FILE--\n--EXPECT--\n");
    let outcome = corpus.run(&["own/r.phpt"]).remove(0);
    assert_eq!(outcome.status, Status::Pass, "{outcome:?}");

    corpus.add("shared/3.phpt", "--TEST--\n--FILE--\necho a\n--EXPECT--\nb\n");
    let outcome = corpus.run(&["own/r.phpt"]).remove(0);
    assert_eq!((outcome.status, outcome.exit_code), (Status::Fail, Some(0)), "{outcome:?}");
    let diff = outcome.diff.unwrap();
    assert!(diff.starts_with("1 pass, 1 fail, 1 skip\nZend/tests/shared/3.phpt: fail\n"), "{diff}");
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
