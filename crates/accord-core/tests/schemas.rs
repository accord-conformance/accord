use std::fs;
use std::path::{Path, PathBuf};

use accord_core::{Format, Status, Verdict, validate_json, validate_toml};
use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn check(format: Format, path: &Path) -> Result<(), Vec<String>> {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    if path.extension().is_some_and(|e| e == "json") {
        validate_json(format, &text)
    } else {
        validate_toml(format, &text)
    }
}

#[test]
fn fixtures() {
    for (format, name, ext, problem) in [
        (Format::Engine, "engine", "toml", "/source/image"),
        (Format::Engine, "engine-build", "toml", "/source/build/rev"),
        (Format::Engine, "engine-probe", "toml", "/probe/version"),
        (Format::Expected, "expected", "toml", "\"reason\" is a required property"),
        (Format::Divergences, "divergences", "toml", "/divergence/0/kind"),
        (Format::Classification, "classification", "toml", "\"refs\" is a required property"),
        (Format::PhpSrcRecord, "php-src", "toml", "/tag"),
        (Format::Engine, "engine-programs", "toml", "/run/cgi"),
        (Format::TestEnv, "test-env", "toml", "/env/MYSQL_TEST_PORT"),
        (Format::Result, "result", "json", "\"diff\" is a required property"),
    ] {
        let fixture =
            |kind| root().join(format!("crates/accord-core/tests/fixtures/{name}.{kind}.{ext}"));
        assert_eq!(check(format, &fixture("valid")), Ok(()), "{name}");
        let errors = check(format, &fixture("invalid")).expect_err(name).join("\n");
        assert!(errors.contains(problem), "{name}: {errors}");
    }
}

#[test]
fn committed_files_match_their_schemas() {
    let mut files = vec![
        (Format::PhpSrcRecord, root().join("corpus/php-src.toml")),
        (Format::TestEnv, root().join("services/env.toml")),
    ];
    for path in entries("classification").filter(|p| p.extension().is_some_and(|e| e == "toml")) {
        files.push((Format::Classification, path));
    }
    for engine in entries("engines").filter(|p| p.is_dir()) {
        files.push((Format::Engine, engine.join("engine.toml")));
        files.push((Format::Expected, engine.join("expected.toml")));
        files.push((Format::Divergences, engine.join("divergences.toml")));
    }
    for (format, path) in files {
        assert_eq!(check(format, &path), Ok(()), "{}", path.display());
    }
}

fn entries(dir: &str) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(root().join(dir)).unwrap().map(|e| e.unwrap().path())
}

#[test]
fn rust_types_match_the_result_schema() {
    let text = fs::read_to_string(root().join("schemas/result.schema.json")).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let properties = &schema["properties"]["results"]["items"]["properties"];
    assert_eq!(json!(Status::ALL), properties["status"]["enum"]);
    assert_eq!(json!(Verdict::ALL), properties["verdict"]["enum"]);
}
