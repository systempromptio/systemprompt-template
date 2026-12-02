//! Files dragged onto the window from the file manager.
//!
//! Whether a drag is
//! over the Drive and which folder it would upload to, and the paths a drop
//! hands over. Rune reports both through the element's drop handlers
//! (`El::on_drop_hover` with `Tx::drag_paths`, `El::on_drop_files`) on
//! Windows, macOS and Linux; this module keeps what the views draw from
//! them ("Drop to upload to {folder}") as plain data the reducer tests.

use std::path::{Path, PathBuf};

/// The folder a drop would land in: its id on the Drive and the name the
/// hint shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropFolder {
    pub id: String,
    pub name: String,
}

/// What the window shows while files are dragged over it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum DropHover {
    #[default]
    Idle,
    // Why: `count` is how many files the drag carries, so the hint can say
    // so; `folder` is where they would go.
    Over {
        folder: DropFolder,
        count: usize,
    },
}

/// The files of one drop and the folder they go to, deduplicated and in
/// the order the system gave them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropUpload {
    pub folder: DropFolder,
    pub paths: Vec<PathBuf>,
}

/// The drag over one drop zone: the folder it targets, and the hover state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileDrop {
    pub hover: DropHover,
}

impl FileDrop {
    pub fn hovered(&mut self, folder: Option<&DropFolder>, over: bool, paths: Option<&[PathBuf]>) {
        let count = paths.map_or(0, |paths| unique(paths).len());
        self.hover = match folder {
            Some(folder) if over && count > 0 => DropHover::Over {
                folder: folder.clone(),
                count,
            },
            _ => DropHover::Idle,
        };
    }

    pub fn dropped(
        &mut self,
        folder: Option<&DropFolder>,
        paths: &[PathBuf],
    ) -> Option<DropUpload> {
        self.hover = DropHover::Idle;
        let paths = unique(paths);
        let folder = folder?.clone();
        (!paths.is_empty()).then_some(DropUpload { folder, paths })
    }

    #[must_use]
    pub const fn target(&self) -> Option<&DropFolder> {
        match &self.hover {
            DropHover::Over { folder, .. } => Some(folder),
            DropHover::Idle => None,
        }
    }
}

fn unique(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut kept: Vec<PathBuf> = Vec::with_capacity(paths.len());
    for path in paths {
        if !path.as_os_str().is_empty() && !kept.iter().any(|seen| same(seen, path)) {
            kept.push(path.clone());
        }
    }
    kept
}

fn same(a: &Path, b: &Path) -> bool {
    a.components().eq(b.components())
}

#[cfg(test)]
#[path = "file_drop_tests.rs"]
mod tests;
