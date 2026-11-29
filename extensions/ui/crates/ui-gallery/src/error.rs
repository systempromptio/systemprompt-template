//! Why the gallery could not read or write a file.

use std::path::PathBuf;

/// A file the tour or the gallery needed, and what went wrong with it.
#[derive(Debug, thiserror::Error)]
pub enum GalleryError {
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

impl GalleryError {
    pub fn io(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.into();
        move |source| Self::Io { path, source }
    }

    pub fn json(path: impl Into<PathBuf>) -> impl FnOnce(serde_json::Error) -> Self {
        let path = path.into();
        move |source| Self::Json { path, source }
    }
}
