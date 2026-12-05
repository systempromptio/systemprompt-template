//! Why a kept artifact could not be read, written or checked.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireError {
    NoIsland,
    TwoIslands,
    BadJson(String),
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
            Self::BadJson(why) => write!(f, "the artifact island is not valid: {why}"),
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

impl std::error::Error for WireError {}
