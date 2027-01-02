//! Reads the variables that tell tests how to reach servers (SPEC §6).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use accord_core::{Format, validate_toml};
use accord_runner::{Matching, TestEnv};
use serde::Deserialize;

use crate::run::glob;
use crate::{Result, at};

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    env: BTreeMap<String, String>,
    #[serde(default)]
    tests: Vec<Tests>,
}

#[derive(Deserialize)]
struct Tests {
    #[serde(rename = "match")]
    pattern: String,
    #[serde(default)]
    env: BTreeMap<String, String>,
    #[serde(default)]
    files: Vec<String>,
}

pub fn read(path: &Path) -> Result<TestEnv> {
    let text = fs::read_to_string(path).map_err(at(path))?;
    validate_toml(Format::TestEnv, &text)
        .map_err(|e| format!("{}: {}", path.display(), e.join("; ")))?;
    let file: File = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let matching = file
        .tests
        .into_iter()
        .map(|t| Ok(Matching { pattern: glob(&t.pattern)?, env: t.env, files: t.files }));
    Ok(TestEnv { all: file.env, matching: matching.collect::<Result<_>>()? })
}
