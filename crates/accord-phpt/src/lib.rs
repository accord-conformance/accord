//! The `.phpt` parser, EXPECTF matcher and output normalization (SPEC §7).
//!
//! Behavior follows `run-tests.php` at php-8.6.1. Line numbers in this crate and in
//! `accord-runner` refer to that file. Tests are bytes, not text: many are not valid UTF-8.

mod matcher;
mod parser;

pub use matcher::{Expectation, normalize};
pub use parser::{Malformed, Sapi, Test, conflict_keys, trim};
