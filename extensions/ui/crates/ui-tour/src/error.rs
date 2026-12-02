//! Why the tour could not read or write a file, and what a capture breaks.

use std::path::PathBuf;

/// A file the tour needed, and what went wrong with it.
#[derive(Debug, thiserror::Error)]
pub enum TourError {
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{}: {source}", path.display())]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("subject {0:?} is not in the tree")]
    NoSubject(String),
}

impl TourError {
    pub fn io(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.into();
        move |source| Self::Io { path, source }
    }

    pub fn json(path: impl Into<PathBuf>) -> impl FnOnce(serde_json::Error) -> Self {
        let path = path.into();
        move |source| Self::Json { path, source }
    }
}

/// A rule or native bar a capture breaks: what was seen, as the tour reports
/// it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{finding}")]
pub struct RuleViolation {
    finding: String,
}

impl RuleViolation {
    pub fn new(finding: impl Into<String>) -> Self {
        Self {
            finding: finding.into(),
        }
    }

    #[must_use]
    pub fn under(self, bar: &str) -> Self {
        Self::new(format!("{bar}: {}", self.finding))
    }
}
