//! Why a theme failed to load.

use std::fmt;
use std::path::PathBuf;

use systemprompt_theme_decl::{ResolveError, Violation};

/// A theme that cannot be read, resolved, validated or handed to Rune.
#[derive(Debug)]
pub enum ThemeError {
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse(serde_json::Error),
    Resolve(ResolveError),
    Contrast(Vec<Violation>),
    Toolkit(String),
    UnknownColourTheme(String),
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::Parse(error) => write!(f, "theme declaration: {error}"),
            Self::Resolve(error) => write!(f, "theme does not resolve: {error}"),
            Self::Contrast(violations) => {
                write!(f, "{} contrast pair(s) fall short:", violations.len())?;
                for violation in violations {
                    write!(f, "\n  {violation}")?;
                }
                Ok(())
            },
            Self::Toolkit(error) => write!(f, "Rune refused the theme: {error}"),
            Self::UnknownColourTheme(id) => write!(f, "no colour theme is called {id}"),
        }
    }
}

impl std::error::Error for ThemeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::Parse(error) => Some(error),
            Self::Resolve(error) => Some(error),
            Self::Contrast(_) | Self::Toolkit(_) | Self::UnknownColourTheme(_) => None,
        }
    }
}
