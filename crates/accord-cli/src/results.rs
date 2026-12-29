//! Reads result files for `compare` and `expect`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use accord_core::{Format, Status, TestId, validate_json};
use serde::Deserialize;

use crate::{Result, at};

pub struct Results {
    pub engine: String,
    pub version: String,
    pub php_src: String,
    pub tests: BTreeMap<TestId, Status>,
}

#[derive(Deserialize)]
struct File {
    engine: Engine,
    corpus: Corpus,
    results: Vec<Entry>,
}

#[derive(Deserialize)]
struct Engine {
    name: String,
    version: String,
}

#[derive(Deserialize)]
struct Corpus {
    #[serde(rename = "php-src")]
    php_src: PhpSrc,
}

#[derive(Deserialize)]
struct PhpSrc {
    tag: String,
}

#[derive(Deserialize)]
struct Entry {
    test: TestId,
    status: Status,
}

impl Results {
    pub fn read(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path).map_err(at(path))?;
        validate_json(Format::Result, &text).map_err(|errors| {
            let shown: Vec<_> = errors.into_iter().take(5).collect();
            format!("{}: {}", path.display(), shown.join("; "))
        })?;
        let file: File =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self {
            engine: file.engine.name,
            version: file.engine.version,
            php_src: file.corpus.php_src.tag,
            tests: file.results.into_iter().map(|r| (r.test, r.status)).collect(),
        })
    }
}
