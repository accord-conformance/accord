use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

const SOURCES: [&str; 2] = ["php-src", "community"];

/// `<source>:<path>`, e.g. `php-src:Zend/tests/add_001.phpt`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TestId(String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidTestId(String);

impl TestId {
    pub fn source(&self) -> &str {
        self.split().0
    }

    pub fn path(&self) -> &str {
        self.split().1
    }

    /// The group a test is reported under: `Zend/tests/<dir>` or `ext/<name>`.
    /// Must match `area_of` in the results repository.
    pub fn area(&self) -> String {
        let (source, path) = self.split();
        let mut dirs: Vec<&str> = path.split('/').collect();
        dirs.pop();
        if source == "community" {
            dirs.insert(0, source);
        }
        let depth = if dirs.starts_with(&["Zend", "tests"]) { 3 } else { 2 };
        dirs.truncate(depth);
        if dirs.is_empty() { "(top level)".to_owned() } else { dirs.join("/") }
    }

    fn split(&self) -> (&str, &str) {
        self.0.split_once(':').expect("checked when parsed")
    }
}

impl FromStr for TestId {
    type Err = InvalidTestId;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.split_once(':') {
            Some((source, path))
                if SOURCES.contains(&source)
                    && path.ends_with(".phpt")
                    && !path.starts_with(['/', '.']) =>
            {
                Ok(Self(text.to_owned()))
            }
            _ => Err(InvalidTestId(text.to_owned())),
        }
    }
}

impl TryFrom<String> for TestId {
    type Error = InvalidTestId;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<TestId> for String {
    fn from(id: TestId) -> Self {
        id.0
    }
}

impl fmt::Display for TestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for InvalidTestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid test ID {:?}: expected <php-src|community>:<path>.phpt", self.0)
    }
}

impl std::error::Error for InvalidTestId {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_splits() {
        let id: TestId = "php-src:Zend/tests/closures/closure_001.phpt".parse().unwrap();
        assert_eq!((id.source(), id.path()), ("php-src", "Zend/tests/closures/closure_001.phpt"));
    }

    #[test]
    fn rejects_malformed_ids() {
        for text in
            ["Zend/tests/a.phpt", "other:a.phpt", "php-src:/a.phpt", "php-src:a.php", "php-src:"]
        {
            assert!(text.parse::<TestId>().is_err(), "{text}");
        }
    }

    #[test]
    fn areas() {
        for (id, area) in [
            ("php-src:Zend/tests/add_001.phpt", "Zend/tests"),
            ("php-src:Zend/tests/closures/x/closure_001.phpt", "Zend/tests/closures"),
            ("php-src:ext/standard/tests/array/a.phpt", "ext/standard"),
            ("php-src:a.phpt", "(top level)"),
            ("community:filter/a.phpt", "community/filter"),
        ] {
            assert_eq!(id.parse::<TestId>().unwrap().area(), area);
        }
    }
}
