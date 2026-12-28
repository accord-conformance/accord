//! `accord corpus-update`: the daily php-src check (SPEC §9).
//!
//! Compares the newest php-src release with the one in `corpus/php-src.toml`.
//! That file records what has been reviewed. It does not pin runs, which always
//! resolve the newest release themselves (SPEC §3).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use accord_core::{Format, TestId, validate_toml};
use serde::Deserialize;

type Result<T> = std::result::Result<T, String>;

#[derive(clap::Args)]
pub struct Args {
    /// The last reviewed release; updated when there is a newer one
    #[arg(long, default_value = "corpus/php-src.toml")]
    record: PathBuf,
    /// Where to write <tag>.md, the full list of new, changed and removed tests
    #[arg(long, default_value = "docs/corpus-updates")]
    reports: PathBuf,
    /// Also write a short summary here, for a pull request description
    #[arg(long)]
    summary: Option<PathBuf>,
    /// The php-src repository to read
    #[arg(long, default_value = "https://github.com/php/php-src")]
    repo: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Release {
    tag: String,
    commit: String,
}

impl Release {
    fn version(&self) -> (u32, u32, u32) {
        parse_stable(&self.tag).expect("checked when read")
    }
}

/// Runs the check and returns a one-line outcome. Files change only on a new release.
pub fn run(args: &Args) -> Result<String> {
    let text = fs::read_to_string(&args.record).map_err(at(&args.record))?;
    validate_toml(Format::PhpSrcRecord, &text)
        .map_err(|e| format!("{}: {}", args.record.display(), e.join("; ")))?;
    let old: Release = toml::from_str(&text).map_err(|e| e.to_string())?;

    let listing = git(Path::new("."), &["ls-remote", "--tags", &args.repo, "refs/tags/php-*"])?;
    let releases = stable_releases(&listing);
    let new = releases.iter().max_by_key(|r| r.version()).ok_or("no php-src releases found")?;
    let recorded = releases
        .iter()
        .find(|r| r.tag == old.tag)
        .ok_or_else(|| format!("{} no longer exists in {}", old.tag, args.repo))?;
    if recorded.commit != old.commit {
        return Err(format!(
            "{} moved from {} to {}; check why before updating {}",
            old.tag,
            old.commit,
            recorded.commit,
            args.record.display()
        ));
    }
    if new.tag == old.tag {
        return Ok(format!("up to date: {} is the newest php-src release", old.tag));
    }

    let changes = Changes::between(&args.repo, &old, new)?;
    let report = args.reports.join(format!("{}.md", new.tag));
    fs::create_dir_all(&args.reports).map_err(at(&args.reports))?;
    fs::write(&report, changes.report(&old, new)).map_err(at(&report))?;
    if let Some(path) = &args.summary {
        fs::write(path, changes.summary(&old, new)).map_err(at(path))?;
    }
    // Last, so that a failure above leaves the update to be retried.
    let comment =
        text.lines().take_while(|l| l.starts_with('#')).fold(String::new(), |s, l| s + l + "\n");
    let record = format!("{comment}tag = \"{}\"\ncommit = \"{}\"\n", new.tag, new.commit);
    fs::write(&args.record, record).map_err(at(&args.record))?;
    Ok(format!("new release: {} -> {}; see {}", old.tag, new.tag, report.display()))
}

fn at(path: &Path) -> impl Fn(std::io::Error) -> String {
    move |e| format!("{}: {e}", path.display())
}

/// `php-8.6.1` but not `php-8.6.1RC1`.
fn parse_stable(tag: &str) -> Option<(u32, u32, u32)> {
    let mut parts = tag.strip_prefix("php-")?.split('.').map(|n| n.parse().ok());
    let version = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

/// Reads `git ls-remote --tags` output. An annotated tag has a second,
/// `^{}` line with the commit it points to, which replaces the first.
fn stable_releases(listing: &str) -> Vec<Release> {
    let mut commits = BTreeMap::new();
    for line in listing.lines() {
        let Some((object, name)) = line.split_once('\t') else { continue };
        let Some(name) = name.strip_prefix("refs/tags/") else { continue };
        let (tag, peeled) = name.strip_suffix("^{}").map_or((name, false), |tag| (tag, true));
        if parse_stable(tag).is_some() && (peeled || !commits.contains_key(tag)) {
            commits.insert(tag, object);
        }
    }
    let release =
        |(tag, commit): (&str, &str)| Release { tag: tag.to_owned(), commit: commit.to_owned() };
    commits.into_iter().map(release).collect()
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git {} failed: {}", args[0], stderr.trim()));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("git {}: {e}", args[0]))
}

/// Test files that differ between two releases, each list sorted by test ID.
/// A renamed test has a new ID, so it is both added and removed.
#[derive(Debug, Default, PartialEq, Eq)]
struct Changes {
    added: Vec<TestId>,
    changed: Vec<TestId>,
    removed: Vec<TestId>,
    run_tests_changed: bool,
    total: usize,
}

impl Changes {
    fn between(repo: &str, old: &Release, new: &Release) -> Result<Self> {
        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        let dir = dir.path();
        git(dir, &["init", "-q", "--bare"])?;
        // Only the file lists are needed, so no file contents are downloaded.
        git(
            dir,
            &[
                "fetch",
                "-q",
                "--no-tags",
                "--depth=1",
                "--filter=blob:none",
                repo,
                &old.commit,
                &new.commit,
            ],
        )?;
        let diff = git(
            dir,
            &[
                "diff-tree",
                "-r",
                "-z",
                "--no-renames",
                "--name-status",
                &old.commit,
                &new.commit,
                "--",
                "*.phpt",
                "run-tests.php",
            ],
        )?;
        let files = git(dir, &["ls-tree", "-r", "-z", "--name-only", &new.commit])?;
        let mut changes = Self::parse(&diff)?;
        changes.total = files.split('\0').filter(|f| f.ends_with(".phpt")).count();
        Ok(changes)
    }

    /// Reads `git diff-tree -z --name-status` output: status, path, status, path, …
    fn parse(diff: &str) -> Result<Self> {
        let mut changes = Self::default();
        let mut fields = diff.split_terminator('\0');
        while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
            if path == "run-tests.php" {
                changes.run_tests_changed = true;
                continue;
            }
            let id = format!("php-src:{path}").parse().map_err(|e| format!("{e}"))?;
            match status {
                "A" => changes.added.push(id),
                "D" => changes.removed.push(id),
                _ => changes.changed.push(id),
            }
        }
        for list in [&mut changes.added, &mut changes.changed, &mut changes.removed] {
            list.sort();
        }
        Ok(changes)
    }

    fn summary(&self, old: &Release, new: &Release) -> String {
        let mut out = format!(
            "php-src released [{new}](https://github.com/php/php-src/releases/tag/{new}). \
             The last reviewed release was {old}.\n\n\
             {new} has {} tests: {} new and {} changed since {old}. {} were removed.\n\
             New and changed tests are `unclassified` until reviewed (SPEC §3).\n\n",
            self.total,
            self.added.len(),
            self.changed.len(),
            self.removed.len(),
            new = new.tag,
            old = old.tag,
        );
        if self.run_tests_changed {
            let _ = writeln!(
                out,
                "- **`run-tests.php` changed.** Check whether the runner needs an update (SPEC §7): \
                 `git diff {} {} -- run-tests.php`.",
                old.tag, new.tag
            );
        }
        out.push_str(
            "- The reference engine was not run on this release. That needs the runner from milestone M1.\n\
             - Only `.phpt` files are compared. A change to a file that a test includes is not listed.\n",
        );

        let mut areas: BTreeMap<String, [usize; 3]> = BTreeMap::new();
        for (column, ids) in [&self.added, &self.changed, &self.removed].into_iter().enumerate() {
            for id in ids {
                areas.entry(id.area()).or_default()[column] += 1;
            }
        }
        if !areas.is_empty() {
            out.push_str("\n| Area | New | Changed | Removed |\n|---|--:|--:|--:|\n");
        }
        for (area, [added, changed, removed]) in areas {
            let _ = writeln!(out, "| `{area}` | {added} | {changed} | {removed} |");
        }
        out
    }

    fn report(&self, old: &Release, new: &Release) -> String {
        let mut out =
            format!("# {} compared with {}\n\n{}", new.tag, old.tag, self.summary(old, new));
        for (title, ids) in
            [("New", &self.added), ("Changed", &self.changed), ("Removed", &self.removed)]
        {
            if !ids.is_empty() {
                let _ = writeln!(out, "\n## {title}\n");
            }
            for id in ids {
                let _ = writeln!(out, "- `{id}`");
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_stable_tags_count() {
        assert_eq!(parse_stable("php-8.10.2"), Some((8, 10, 2)));
        for tag in ["php-8.6.1RC1", "php-8.6.0beta3", "php-8.6", "php-8.6.1.2", "yaf-1.0.0"] {
            assert_eq!(parse_stable(tag), None, "{tag}");
        }
    }

    #[test]
    fn peeled_commit_wins_and_versions_compare_as_numbers() {
        let listing = "aa\trefs/tags/php-8.9.0\nbb\trefs/tags/php-8.9.0^{}\n\
                       cc\trefs/tags/php-8.10.0\ndd\trefs/tags/php-8.11.0RC1\n";
        let releases = stable_releases(listing);
        let newest = releases.iter().max_by_key(|r| r.version()).unwrap();
        assert_eq!((newest.tag.as_str(), newest.commit.as_str()), ("php-8.10.0", "cc"));
        assert_eq!(releases.iter().find(|r| r.tag == "php-8.9.0").unwrap().commit, "bb");
    }
}
