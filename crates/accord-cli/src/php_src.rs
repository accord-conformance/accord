//! php-src releases, read from the tags of its repository.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::Result;
use crate::git::git;

pub const REPO: &str = "https://github.com/php/php-src";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Release {
    pub tag: String,
    pub commit: String,
}

impl Release {
    fn version(&self) -> (u32, u32, u32) {
        parse_stable(&self.tag).expect("only stable releases are listed")
    }
}

/// Every stable release.
pub struct Releases(Vec<Release>);

impl Releases {
    pub fn fetch(repo: &str) -> Result<Self> {
        let listing = git(Path::new("."), &["ls-remote", "--tags", repo, "refs/tags/php-*"])?;
        let releases = Self(stable_releases(&listing));
        if releases.0.is_empty() {
            Err(format!("no php-src releases found in {repo}"))
        } else {
            Ok(releases)
        }
    }

    pub fn newest(&self) -> &Release {
        self.0.iter().max_by_key(|r| r.version()).expect("checked when fetched")
    }

    pub fn find(&self, tag: &str) -> Result<&Release> {
        self.0
            .iter()
            .find(|r| r.tag == tag)
            .ok_or_else(|| format!("{tag} is not a stable php-src release"))
    }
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
