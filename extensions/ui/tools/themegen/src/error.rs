//! The ways a generation run fails before it can compare or write anything.

use std::fmt;
use std::path::PathBuf;

use systemprompt_theme_decl::{ResolveError, UnknownRole};

#[derive(Debug)]
pub(crate) enum Error {
    Usage(String),
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    Resolve {
        path: PathBuf,
        source: ResolveError,
    },
    Placement {
        line: usize,
        message: &'static str,
    },
    NoTheme {
        id: String,
        dir: PathBuf,
    },
    Role(UnknownRole),
    Extra(&'static str),
    Licence(PathBuf),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(f, "{message}"),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Json { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Resolve { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Placement { line, message } => write!(f, "placement.list line {line}: {message}"),
            Self::NoTheme { id, dir } => write!(f, "no theme {id} under {}", dir.display()),
            Self::Role(source) => write!(f, "{source}"),
            Self::Extra(name) => write!(f, "the theme declares no extra colour {name}"),
            Self::Licence(path) => {
                write!(f, "{} is missing beside the bundled fonts", path.display())
            },
        }
    }
}

impl std::error::Error for Error {}
