//! Types and file formats shared by every Accord crate (SPEC §3, §6, §7).

mod schema;
mod test_id;

pub use schema::{Format, validate_json, validate_toml};
pub use test_id::{InvalidTestId, TestId};

use std::fmt;

use serde::{Deserialize, Serialize};

/// How far a test may be used to judge an engine (SPEC §3).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    Normative,
    ZendArtifact,
    ImplementationDefined,
    Disputed,
    #[default]
    Unclassified,
}

impl Verdict {
    pub const ALL: [Self; 5] = [
        Self::Normative,
        Self::ZendArtifact,
        Self::ImplementationDefined,
        Self::Disputed,
        Self::Unclassified,
    ];

    pub fn is_scored(self) -> bool {
        matches!(self, Self::Normative | Self::Disputed | Self::Unclassified)
    }
}

/// The name in the file formats.
impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

/// The outcome of one test on one engine (SPEC §7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    Pass,
    Fail,
    Skip,
    Xfail,
    Xpass,
    MissingCapability,
    Unsupported,
    Timeout,
    Crash,
    HarnessError,
}

impl Status {
    pub const ALL: [Self; 10] = [
        Self::Pass,
        Self::Fail,
        Self::Skip,
        Self::Xfail,
        Self::Xpass,
        Self::MissingCapability,
        Self::Unsupported,
        Self::Timeout,
        Self::Crash,
        Self::HarnessError,
    ];

    /// Whether the engine needs an entry in `expected.toml` (SPEC §5). An invalid SKIPIF or CLEAN
    /// is the engine's failure too, because the engine runs them.
    pub fn is_failure(self) -> bool {
        matches!(self, Self::Fail | Self::Timeout | Self::Crash | Self::HarnessError)
    }
}

/// The name in result files.
impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}
