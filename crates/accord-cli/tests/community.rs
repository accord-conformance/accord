//! The rules for the tests in `corpus/community/` that need no engine (SPEC §8).

use std::fs;
use std::path::{Path, PathBuf};

use accord_phpt::Test;
use regex::Regex;

fn problems(path: &str, text: &[u8]) -> Vec<String> {
    let mut problems = Vec::new();
    if !matches(r"^[a-z0-9_]+(/[a-z0-9_]+)+\.phpt$", path) {
        problems.push("the path must be <area>/<name>.phpt, in lowercase".to_owned());
    }
    let test = match Test::parse(text, |_| None) {
        Ok(test) => test,
        Err(error) => {
            problems.push(error.0);
            return problems;
        }
    };
    if let Some(section) = test.unsupported() {
        problems.push(format!("Accord does not support --{section}-- yet"));
    }
    let description = String::from_utf8_lossy(test.get("DESCRIPTION").unwrap_or_default());
    let origins: Vec<_> = description
        .lines()
        .filter(|l| ["origin:", "doc:", "ecosystem:"].iter().any(|key| l.starts_with(key)))
        .collect();
    let valid = r"^(origin: bug in [a-z0-9-]+ https://\S+|doc: https://www\.php\.net/\S+|ecosystem: \S.* https://\S+)$";
    match origins[..] {
        [line] if matches(valid, line) => {}
        [line] => problems.push(format!("invalid origin: {line}")),
        _ => problems.push(format!("--DESCRIPTION-- has {} origins, not one", origins.len())),
    }
    problems
}

fn matches(pattern: &str, text: &str) -> bool {
    Regex::new(pattern).unwrap().is_match(text)
}

#[test]
fn community_tests_follow_the_rules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/community");
    let mut files = Vec::new();
    find(&root, &mut files);
    files.sort();
    let mut found = Vec::new();
    for file in &files {
        let path = file.strip_prefix(&root).unwrap().to_str().unwrap();
        // The README is the only other file.
        if path == "README.md" {
            continue;
        }
        let problems = problems(path, &fs::read(file).unwrap());
        found.extend(problems.into_iter().map(|p| format!("{path}: {p}")));
    }
    assert!(files.len() > 1);
    assert!(found.is_empty(), "\n{}", found.join("\n"));
}

fn find(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() { find(&path, files) } else { files.push(path) }
    }
}

#[test]
fn mistakes_are_found() {
    let check = |path: &str, description: &str| {
        let text = format!(
            "--TEST--\nt\n--DESCRIPTION--\n{description}\n--FILE--\n<?php\n--EXPECT--\na\n"
        );
        problems(path, text.as_bytes()).join("; ")
    };
    for origin in [
        "origin: bug in php-rust https://example.org/1",
        "Why.\ndoc: https://www.php.net/round",
        "ecosystem: Some Project https://example.org/1",
    ] {
        assert_eq!(check("math/a.phpt", origin), "", "{origin}");
    }
    let good = "doc: https://www.php.net/round";
    for (path, description, problem) in [
        ("a.phpt", good, "the path must be"),
        ("math/A b.phpt", good, "the path must be"),
        ("math/a.phpt", "Why.", "has 0 origins"),
        ("math/a.phpt", "doc: https://www.php.net/a\ndoc: https://www.php.net/b", "has 2 origins"),
        ("math/a.phpt", "origin: bug in zphp", "invalid origin"),
        ("math/a.phpt", "doc: https://example.org/", "invalid origin"),
    ] {
        assert!(check(path, description).contains(problem), "{path} {description}");
    }
    let cgi = b"--TEST--\nt\n--DESCRIPTION--\ndoc: https://www.php.net/a\n--GET--\na=1\n--FILE--\n--EXPECT--\n";
    assert_eq!(problems("a/b.phpt", cgi), ["Accord does not support --GET-- yet"]);
}
