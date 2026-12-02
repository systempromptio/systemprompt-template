//! The system's folder dialog over the window that asks.
//!
//! A project, the
//! folder the Drive syncs into, a place to export to. Rune shows it
//! (`Tx::open_folder`, the `native-file-dialog` feature) on Windows, macOS
//! and Linux; the request and its outcome are plain data, so every caller
//! reads the answer the same way.

use std::path::PathBuf;

use systemprompt_ui_views::components::theme::rune::{FileDialogOptions, FileDialogResult, Tx};

/// What the dialog asks: its title and the folder it opens at (the
/// system's choice when `None`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderRequest {
    pub title: String,
    pub start: Option<PathBuf>,
}

#[must_use]
pub fn options(request: &FolderRequest) -> FileDialogOptions {
    FileDialogOptions {
        title: request.title.clone(),
        directory: request.start.clone().filter(|start| start.is_dir()),
        ..FileDialogOptions::default()
    }
}

pub fn ask<S: 'static>(
    tx: &mut Tx,
    request: &FolderRequest,
    on_outcome: impl FnOnce(&mut S, FileDialogResult, &mut Tx) + 'static,
) {
    tx.open_folder(options(request), on_outcome);
}

#[cfg(test)]
#[path = "folder_picker_tests.rs"]
mod tests;
