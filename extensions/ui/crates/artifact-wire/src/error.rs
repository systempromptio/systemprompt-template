//! Why a kept artifact could not be read, written or checked.

use std::fmt;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub enum WireError {
    NoIsland,
    TwoIslands,
    BadJson(Arc<serde_json::Error>),
    WrongFormat(String),
    Nested { block: usize },
    BadPath(String),
    Invalid(Vec<Invalid>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid {
    pub at: String,
    pub why: String,
}

impl Invalid {
    pub fn new(at: impl Into<String>, why: impl Into<String>) -> Self {
        Self {
            at: at.into(),
            why: why.into(),
        }
    }
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoIsland => f.write_str("the document holds no artifact island"),
            Self::TwoIslands => f.write_str("the document holds more than one artifact island"),
            Self::BadJson(cause) => write!(f, "the artifact island is not valid: {cause}"),
            Self::WrongFormat(found) => write!(f, "unknown artifact format {found:?}"),
            Self::Nested { block } => write!(f, "block {block} nests a dashboard"),
            Self::BadPath(path) => write!(f, "not a path: {path:?}"),
            Self::Invalid(list) => {
                f.write_str("the artifact is not valid:")?;
                for item in list {
                    write!(f, " {}: {};", item.at, item.why)?;
                }
                Ok(())
            },
        }
    }
}

impl PartialEq for WireError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::NoIsland, Self::NoIsland) | (Self::TwoIslands, Self::TwoIslands) => true,
            (Self::BadJson(a), Self::BadJson(b)) => {
                a.classify() == b.classify() && a.line() == b.line() && a.column() == b.column()
            },
            (Self::WrongFormat(a), Self::WrongFormat(b)) | (Self::BadPath(a), Self::BadPath(b)) => {
                a == b
            },
            (Self::Nested { block: a }, Self::Nested { block: b }) => a == b,
            (Self::Invalid(a), Self::Invalid(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for WireError {}

impl std::error::Error for WireError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::BadJson(cause) => Some(cause.as_ref()),
            _ => None,
        }
    }
}
