//! The system's Save dialog over the window that asks.
//!
//! It serves a document the
//! person downloads: it offers the document's name, filtered to its
//! extension, and the bytes are written where the person chose. Rune shows
//! the dialog (`Tx::save_file`, the `native-file-dialog` feature) on
//! Windows, macOS and Linux; the request and its outcome are plain data.

use std::path::{Path, PathBuf};

use systemprompt_ui_views::components::theme::rune::{FileDialogOptions, FileDialogResult, Tx};

/// What the dialog asks: its title, the name it offers and the folder it
/// opens in (the system's choice when `None`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveRequest {
    pub title: String,
    pub file_name: String,
    pub directory: Option<PathBuf>,
}

/// What the person did with the dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveOutcome {
    Chosen(PathBuf),
    // Why: the person closed it: nothing is read and nothing is written.
    Closed,
    // Why: no dialog could show; the reason is the system's.
    Unavailable(String),
}

/// Why the bytes did not reach the chosen place.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("could not write {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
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

#[must_use]
pub fn outcome(result: FileDialogResult) -> SaveOutcome {
    match result {
        Ok(Some(path)) => SaveOutcome::Chosen(path),
        Ok(None) => SaveOutcome::Closed,
        Err(error) => SaveOutcome::Unavailable(error.to_string()),
    }
}

pub fn ask<S: 'static>(
    tx: &mut Tx,
    request: &SaveRequest,
    on_outcome: impl FnOnce(&mut S, SaveOutcome, &mut Tx) + 'static,
) {
    tx.save_file(
        options(request),
        move |state: &mut S, result, tx: &mut Tx| {
            on_outcome(state, outcome(result), tx);
        },
    );
}

pub fn write(path: &Path, bytes: &[u8]) -> Result<(), SaveError> {
    std::fs::write(path, bytes).map_err(|source| SaveError::Write {
        path: path.to_path_buf(),
        source,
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
