//! The system's Save dialog over the window that asks.
//!
//! It serves a document the
//! person downloads: it offers the document's name, filtered to its
//! extension, and the bytes are written where the person chose. Rune shows
//! the dialog (`Tx::save_file`, the `native-file-dialog` feature) on
//! Windows, macOS and Linux; the request and its outcome are plain data.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use systemprompt_ui_views::components::theme::rune::{
    FileDialogError, FileDialogOptions, FileDialogResult, Tx,
};

/// What the dialog asks: its title, the name it offers and the folder it
/// opens in (the system's choice when `None`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveRequest {
    pub title: String,
    pub file_name: String,
    pub directory: Option<PathBuf>,
}

/// Why a document was not saved: no dialog could show, or the bytes did
/// not reach the chosen place.
#[derive(Debug, Clone, thiserror::Error)]
pub enum SaveError {
    #[error(transparent)]
    Dialog(#[from] FileDialogError),
    #[error("could not write {path}: {source}")]
    Write {
        path: PathBuf,
        source: Arc<std::io::Error>,
    },
}

#[must_use]
pub fn options(request: &SaveRequest) -> FileDialogOptions {
    let base = FileDialogOptions {
        title: request.title.clone(),
        directory: request.directory.clone(),
        file_name: Some(request.file_name.clone()),
        ..FileDialogOptions::default()
    };
    match extension(&request.file_name) {
        Some(ext) => {
            let label = ext.to_uppercase();
            base.filter(label, &[ext.as_str()])
        },
        None => base,
    }
}

pub fn ask<S: 'static>(
    tx: &mut Tx,
    request: &SaveRequest,
    on_outcome: impl FnOnce(&mut S, FileDialogResult, &mut Tx) + 'static,
) {
    tx.save_file(options(request), on_outcome);
}

pub fn write(path: &Path, bytes: &[u8]) -> Result<(), SaveError> {
    std::fs::write(path, bytes).map_err(|source| SaveError::Write {
        path: path.to_path_buf(),
        source: Arc::new(source),
    })
}

fn extension(name: &str) -> Option<String> {
    Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str())
        .filter(|ext| !ext.is_empty())
        .map(str::to_ascii_lowercase)
}

#[cfg(test)]
#[path = "save_dialog_tests.rs"]
mod tests;
