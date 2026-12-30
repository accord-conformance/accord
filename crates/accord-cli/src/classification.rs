//! Reviewed verdicts from `classification/*.toml` (SPEC §6).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use accord_core::{Format, TestId, Verdict, validate_toml};
use regex::Regex;
use serde::Deserialize;

use crate::run::glob;
use crate::{Result, at};

pub struct Classification {
    entries: Vec<Entry>,
}

struct Entry {
    /// `None` if `text` is the exact ID of a test.
    glob: Option<Regex>,
    text: String,
    verdict: Verdict,
    file: PathBuf,
}

#[derive(Default, Deserialize)]
struct File {
    #[serde(default)]
    entry: Vec<RawEntry>,
}

#[derive(Deserialize)]
struct RawEntry {
    #[serde(rename = "match")]
    pattern: String,
    verdict: Verdict,
}

/// The verdicts of some tests, and what is wrong with the entries for them.
#[derive(Debug, PartialEq, Eq)]
pub struct Applied {
    pub verdicts: BTreeMap<TestId, Verdict>,
    /// Entries that give one test different verdicts.
    pub conflicts: Vec<String>,
    /// Entries that match none of the tests.
    pub unused: Vec<String>,
}

impl Classification {
    /// Reads every `.toml` file in `dir`.
    pub fn read(dir: &Path) -> Result<Self> {
        let mut files = fs::read_dir(dir)
            .and_then(|entries| entries.map(|e| Ok(e?.path())).collect::<std::io::Result<Vec<_>>>())
            .map_err(at(dir))?;
        files.retain(|path| path.extension().is_some_and(|e| e == "toml"));
        files.sort();
        let mut entries = Vec::new();
        for path in files {
            let text = fs::read_to_string(&path).map_err(at(&path))?;
            validate_toml(Format::Classification, &text)
                .map_err(|e| format!("{}: {}", path.display(), e.join("; ")))?;
            let file: File =
                toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            for RawEntry { pattern, verdict } in file.entry {
                let glob = pattern.contains(['*', '?']).then(|| glob(&pattern)).transpose()?;
                entries.push(Entry { glob, text: pattern, verdict, file: path.clone() });
            }
        }
        Ok(Self { entries })
    }

    /// An exact ID wins over a glob (SPEC §6).
    pub fn apply(&self, tests: &[TestId]) -> Applied {
        let mut used = vec![false; self.entries.len()];
        let mut applied =
            Applied { verdicts: BTreeMap::new(), conflicts: Vec::new(), unused: Vec::new() };
        for test in tests {
            let id = test.to_string();
            let (mut exact, mut globs) = (Vec::new(), Vec::new());
            for (entry, used) in self.entries.iter().zip(&mut used) {
                let list = match &entry.glob {
                    None if entry.text == id => &mut exact,
                    Some(glob) if glob.is_match(&id) => &mut globs,
                    _ => continue,
                };
                list.push(entry);
                *used = true;
            }
            let entries = if exact.is_empty() { globs } else { exact };
            let Some(first) = entries.first() else { continue };
            if let Some(other) = entries.iter().find(|e| e.verdict != first.verdict) {
                applied.conflicts.push(format!("`{id}`: {first} and {other}"));
            }
            applied.verdicts.insert(test.clone(), first.verdict);
        }
        let unused = self.entries.iter().zip(used).filter(|(_, used)| !used);
        applied.unused = unused.map(|(entry, _)| entry.to_string()).collect();
        applied
    }
}

impl std::fmt::Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "`{}` ({}, {})", self.text, self.verdict, self.file.display())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(files: &[&[(&str, &str)]], tests: &[&str]) -> Applied {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("README.md"), "not read").unwrap();
        for (i, entries) in files.iter().enumerate() {
            let text: String = entries
                .iter()
                .map(|(m, v)| {
                    format!("[[entry]]\nmatch = \"{m}\"\nverdict = \"{v}\"\nrationale = \"r\"\n")
                })
                .collect();
            fs::write(dir.path().join(format!("{i}.toml")), text).unwrap();
        }
        let tests: Vec<TestId> = tests.iter().map(|t| t.parse().unwrap()).collect();
        Classification::read(dir.path()).unwrap().apply(&tests)
    }

    #[test]
    fn an_exact_id_beats_a_glob_in_any_order() {
        let glob = [("php-src:Zend/tests/gc_*.phpt", "zend-artifact")];
        let exact = [("php-src:Zend/tests/gc_1.phpt", "normative")];
        let tests =
            ["php-src:Zend/tests/gc_1.phpt", "php-src:Zend/tests/gc_2.phpt", "php-src:a.phpt"];
        for files in [[&glob[..], &exact[..]], [&exact[..], &glob[..]]] {
            let applied = apply(&files, &tests);
            let verdicts: Vec<_> = applied.verdicts.values().copied().collect();
            assert_eq!(verdicts, [Verdict::Normative, Verdict::ZendArtifact]);
            assert!(applied.conflicts.is_empty() && applied.unused.is_empty());
        }
    }

    #[test]
    fn conflicts_and_unused_entries_are_found() {
        let a = [("php-src:a/*.phpt", "zend-artifact"), ("php-src:gone.phpt", "normative")];
        let b =
            [("php-src:a/**.phpt", "implementation-defined"), ("php-src:a/2.phpt", "normative")];
        let applied = apply(&[&a, &b], &["php-src:a/1.phpt", "php-src:a/2.phpt"]);
        // The exact entry decides the second test, so the globs do not conflict there.
        assert_eq!(applied.conflicts.len(), 1);
        assert!(
            applied.conflicts[0]
                .starts_with("`php-src:a/1.phpt`: `php-src:a/*.phpt` (zend-artifact, ")
        );
        assert_eq!(applied.unused.len(), 1);
        assert!(applied.unused[0].starts_with("`php-src:gone.phpt` (normative, "));
        assert!(apply(&[&a[..1], &a[..1]], &["php-src:a/1.phpt"]).conflicts.is_empty());
    }

    #[test]
    fn invalid_files_and_missing_directories_are_errors() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("x.toml"), "[[entry]]\nmatch = \"a\"\n").unwrap();
        assert!(Classification::read(dir.path()).is_err_and(|e| e.contains("x.toml")));
        assert!(Classification::read(&dir.path().join("none")).is_err());
    }
}
