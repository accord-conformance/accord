use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::{PermissionsExt, lchown, symlink};
use std::path::{Component, Path, PathBuf};

use tempfile::TempDir;

use crate::User;

/// The files that tests need, copied out of the corpus once per run, so that no test
/// can change the corpus itself.
pub struct Support {
    dir: TempDir,
    user: Option<User>,
}

/// A fresh directory for one test. It looks like the corpus: the test's own suite, such
/// as `ext/standard/tests`, is a private copy, and the other suites are links.
pub struct Sandbox {
    pub root: PathBuf,
    /// The directory of the test file.
    pub dir: PathBuf,
    /// `TMPDIR` for the test.
    pub tmp: PathBuf,
    /// Where the links lead.
    pub shared: PathBuf,
    user: Option<User>,
}

const CACHE: &str = "php-run-tests";

impl Sandbox {
    /// The directory that `run-tests.php` offers for sharing between tests.
    pub fn cache(&self) -> PathBuf {
        self.tmp.join(CACHE)
    }

    /// Writes a file that belongs to the test.
    pub fn write(&self, path: &Path, content: &[u8]) -> io::Result<()> {
        fs::write(path, content)?;
        give(path, self.user)
    }
}

impl Support {
    pub fn new(corpus: &Path, user: Option<User>) -> io::Result<Self> {
        let dir = tempfile::Builder::new().prefix("accord-").tempdir()?;
        let support = Self { dir, user };
        copy_suites(corpus, &support.shared(), false)?;
        // php-src's tests of its own runner start this file.
        let run_tests = corpus.join("run-tests.php");
        if run_tests.is_file() {
            fs::create_dir_all(support.shared())?;
            fs::copy(run_tests, support.shared().join("run-tests.php"))?;
        }
        give(support.dir.path(), user)?;
        Ok(support)
    }

    fn shared(&self) -> PathBuf {
        self.dir.path().join("shared")
    }

    /// `path` is the test's path in the corpus, and `number` is unique in this run. The
    /// `.phpt` files of the suite are left out unless `with_tests` is set, because few
    /// tests need them and there are thousands. `other` is a second suite to copy, because a test must
    /// not see one file at two places: through a link and in its own suite.
    pub fn sandbox(
        &self,
        number: usize,
        path: &Path,
        with_tests: bool,
        other: Option<&Path>,
    ) -> io::Result<Sandbox> {
        let root = self.dir.path().join(number.to_string());
        let tmp = self.dir.path().join(format!("{number}.tmp"));
        fs::create_dir_all(tmp.join(CACHE))?;
        let suites: Vec<_> = [Some(path), other].into_iter().flatten().map(suite_of).collect();
        self.lay_out(&root, Path::new(""), &suites, with_tests)?;
        let dir = root.join(path.parent().unwrap_or(Path::new("")));
        fs::create_dir_all(&dir)?;
        give(&root, self.user)?;
        give(&tmp, self.user)?;
        Ok(Sandbox { root, dir, tmp, shared: self.shared(), user: self.user })
    }

    /// Copies the suites in a directory of the corpus, and links the rest.
    fn lay_out(
        &self,
        root: &Path,
        dir: &Path,
        suites: &[PathBuf],
        with_tests: bool,
    ) -> io::Result<()> {
        let (from, to) = (self.shared().join(dir), root.join(dir));
        if suites.iter().any(|suite| suite == dir) {
            return copy_tree(&from, &to, with_tests);
        }
        if !suites.iter().any(|suite| suite.starts_with(dir)) {
            return symlink(from, to);
        }
        fs::create_dir_all(&to)?;
        for entry in entries(&from)? {
            self.lay_out(root, &dir.join(entry.file_name()), suites, with_tests)?;
        }
        Ok(())
    }
}

impl Drop for Support {
    fn drop(&mut self) {
        remove(self.dir.path());
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        remove(&self.root);
        remove(&self.tmp);
    }
}

/// The path up to and including the first `tests` directory.
fn suite_of(path: &Path) -> PathBuf {
    let parent = path.parent().unwrap_or(Path::new(""));
    let mut suite = PathBuf::new();
    for name in parent.components() {
        suite.push(name);
        if name == Component::Normal("tests".as_ref()) {
            break;
        }
    }
    suite
}

fn entries(dir: &Path) -> io::Result<Vec<fs::DirEntry>> {
    if dir.is_dir() { fs::read_dir(dir)?.collect() } else { Ok(Vec::new()) }
}

/// Copies everything in `tests` directories.
fn copy_suites(from: &Path, to: &Path, in_suite: bool) -> io::Result<()> {
    for entry in entries(from)? {
        let (path, name) = (entry.path(), entry.file_name());
        if entry.file_type()?.is_dir() {
            if name != ".git" {
                copy_suites(&path, &to.join(&name), in_suite || name == "tests")?;
            }
        } else if in_suite {
            fs::create_dir_all(to)?;
            fs::copy(&path, to.join(&name))?;
        }
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path, with_tests: bool) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in entries(from)? {
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target, with_tests)?;
        // PDO's support files read `common.phpt` in the directory of the test.
        } else if with_tests
            || target.extension().is_none_or(|e| e != "phpt")
            || target.ends_with("common.phpt")
        {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Makes the user the owner of a file, or of a directory and all it contains.
fn give(path: &Path, user: Option<User>) -> io::Result<()> {
    let Some(User { id, group }) = user else { return Ok(()) };
    lchown(path, Some(id), Some(group))?;
    if path.is_dir() && !path.is_symlink() {
        for entry in entries(path)? {
            give(&entry.path(), user)?;
        }
    }
    Ok(())
}

/// Removes a directory, also when a test took away its own permissions. What cannot be
/// removed stays in the temporary directory, because it says nothing about the test.
fn remove(dir: &Path) {
    if fs::remove_dir_all(dir).is_err() {
        make_writable(dir);
        let _ = fs::remove_dir_all(dir);
    }
}

fn make_writable(dir: &Path) {
    let _ = fs::set_permissions(dir, Permissions::from_mode(0o700));
    for entry in entries(dir).unwrap_or_default() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            make_writable(&entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_cannot_reach_the_corpus() {
        let corpus = tempfile::tempdir().unwrap();
        for file in [
            "ext/a/tests/a.phpt",
            "ext/a/tests/a.inc",
            "ext/a/tests/common.phpt",
            "ext/b/tests/sub/b.inc",
            "ext/a/a.c",
        ] {
            let path = corpus.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "corpus").unwrap();
        }
        let support = Support::new(corpus.path(), None).unwrap();
        let sandbox = support.sandbox(1, Path::new("ext/a/tests/a.phpt"), false, None).unwrap();
        assert_eq!(sandbox.dir, sandbox.root.join("ext/a/tests"));
        assert!(!sandbox.dir.join("a.phpt").exists() && !sandbox.root.join("ext/a/a.c").exists());
        assert!(sandbox.dir.join("common.phpt").exists());
        assert!(sandbox.dir.join("../../b/tests/sub/b.inc").exists());

        fs::write(sandbox.dir.join("a.inc"), "changed").unwrap();
        fs::write(sandbox.root.join("ext/b/tests/sub/b.inc"), "changed").unwrap();
        let next = support.sandbox(2, Path::new("ext/a/tests/a.phpt"), true, None).unwrap();
        assert_eq!(fs::read(next.dir.join("a.inc")).unwrap(), b"corpus");
        assert!(next.dir.join("a.phpt").exists());
        assert_eq!(fs::read(corpus.path().join("ext/b/tests/sub/b.inc")).unwrap(), b"corpus");

        let other = Some(Path::new("ext/b/tests/common.phpt"));
        let both = support.sandbox(3, Path::new("ext/a/tests/a.phpt"), false, other).unwrap();
        for file in ["ext/a/tests/a.inc", "ext/b/tests/sub/b.inc"] {
            let real = both.root.join(file).canonicalize().unwrap();
            assert_eq!(real, both.root.canonicalize().unwrap().join(file));
        }
    }

    #[test]
    fn removes_locked_directories() {
        let dir = tempfile::tempdir().unwrap();
        let locked = dir.path().join("x/locked");
        fs::create_dir_all(locked.join("y")).unwrap();
        fs::set_permissions(&locked, Permissions::from_mode(0o000)).unwrap();
        remove(&dir.path().join("x"));
        assert!(!dir.path().join("x").exists());
    }

    #[test]
    fn suites() {
        assert_eq!(suite_of(Path::new("Zend/tests/gc/a.phpt")), Path::new("Zend/tests"));
        assert_eq!(suite_of(Path::new("tests/basic/tests/a.phpt")), Path::new("tests"));
        assert_eq!(suite_of(Path::new("filter/a.phpt")), Path::new("filter"));
    }
}
