//! What the window's composer offers and the lists behind its "/" and "@":
//!
//! every control (attach, a paste or a drop, Up for the last message, the
//! commands and the file mentions), the session's commands as the engine lists
//! them for the folder, and the project's files, read off the UI thread, a
//! bounded walk that leaves out version control, dependency and build folders.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use systemprompt_ui_views::composer::ComposerOffers;
use systemprompt_ui_views::pickers::{PickerKind, PickerList, command_items, file_items};

use super::LiveApp;

pub const OFFERS: ComposerOffers = ComposerOffers::ALL;

// Why: the most files a mention lists; the walk stops there, so a huge tree
// costs a bounded read and the list stays quick to rank.
pub const MAX_FILES: usize = 5_000;

const SKIPPED: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    ".venv",
    "__pycache__",
    "dist",
    "build",
];

pub const NO_PROJECT: &str = "Choose a project folder first";

// Why: blocking; run on the runtime's blocking pool. Paths are relative to
// `root`, as the engine resolves an attachment against the session's folder.
pub fn project_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let mut waiting = VecDeque::from([PathBuf::new()]);
    while let Some(relative) = waiting.pop_front() {
        let entries = std::fs::read_dir(root.join(&relative)).map_err(|e| e.to_string());
        let entries = match entries {
            Ok(entries) => entries,
            Err(cause) if relative.as_os_str().is_empty() => return Err(cause),
            Err(_) => continue,
        };
        let mut names: Vec<(PathBuf, bool)> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let dir = entry.file_type().ok()?.is_dir();
                Some((relative.join(entry.file_name()), dir))
            })
            .collect();
        names.sort();
        for (path, dir) in names {
            let skipped = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| SKIPPED.contains(&n));
            match (dir, skipped) {
                (_, true) => {},
                (true, false) => waiting.push_back(path),
                (false, false) => found.push(path),
            }
            if found.len() >= MAX_FILES {
                return Ok(found);
            }
        }
    }
    Ok(found)
}

impl LiveApp {
    // Why: the list the open picker shows when the composer opened it; the
    // model and project lists are the view's own.
    #[must_use]
    pub fn suggestion_list(&self) -> Option<PickerList> {
        let kind = self
            .composing
            .suggesting
            .filter(|k| Some(*k) == self.picker.kind())?;
        let list = match kind {
            PickerKind::Command => self
                .composing
                .commands
                .as_ref()
                .map(|read| read.as_ref().map(|commands| command_items(commands, &[]))),
            _ => self
                .composing
                .files
                .as_ref()
                .map(|read| read.as_ref().map(|files| file_items(files, &[]))),
        };
        Some(match list {
            None => PickerList::Loading,
            Some(Ok(items)) => PickerList::Ready(items),
            Some(Err(cause)) => PickerList::Failed {
                cause: cause.clone(),
            },
        })
    }
}
