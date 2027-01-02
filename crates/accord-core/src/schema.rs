use serde_json::Value;

/// A file format with a JSON Schema in `schemas/` (SPEC §6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Engine,
    Expected,
    Divergences,
    Classification,
    PhpSrcRecord,
    TestEnv,
    Result,
}

impl Format {
    fn schema(self) -> &'static str {
        match self {
            Self::Engine => include_str!("../../../schemas/engine.schema.json"),
            Self::Expected => include_str!("../../../schemas/expected.schema.json"),
            Self::Divergences => include_str!("../../../schemas/divergences.schema.json"),
            Self::Classification => include_str!("../../../schemas/classification.schema.json"),
            Self::PhpSrcRecord => include_str!("../../../schemas/php-src.schema.json"),
            Self::TestEnv => include_str!("../../../schemas/test-env.schema.json"),
            Self::Result => include_str!("../../../schemas/result.schema.json"),
        }
    }
}

/// Checks TOML text against the schema. The error lists every problem found.
pub fn validate_toml(format: Format, text: &str) -> Result<(), Vec<String>> {
    let value = toml::from_str(text).map_err(|e| vec![e.to_string()])?;
    validate(format, &value)
}

/// Checks JSON text against the schema. The error lists every problem found.
pub fn validate_json(format: Format, text: &str) -> Result<(), Vec<String>> {
    let value = serde_json::from_str(text).map_err(|e| vec![e.to_string()])?;
    validate(format, &value)
}

fn validate(format: Format, value: &Value) -> Result<(), Vec<String>> {
    let schema: Value = serde_json::from_str(format.schema()).expect("schemas are valid JSON");
    let validator = jsonschema::validator_for(&schema).expect("schemas are valid JSON Schema");
    let errors: Vec<String> =
        validator.iter_errors(value).map(|e| format!("{}: {e}", e.instance_path())).collect();
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}
