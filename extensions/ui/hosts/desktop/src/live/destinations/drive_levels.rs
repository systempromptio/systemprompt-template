//! The Drive's folder tree, read one level at a time.
//!
//! The instance lists the folders under one parent per read, so a folder opened
//! reads its own subfolders and documents, and a reload reads the root and
//! every open folder again, keeping what is open open.

use std::collections::{HashMap, HashSet};

use systemprompt_drive::view::DocumentItem;
use systemprompt_harness::client::screen::drive::{
    DriveLoad, FolderNode, folder_tree, sort_documents,
};
use systemprompt_identifiers::DocumentFolderId;
use systemprompt_models::documents::client::DriveFolder;

use super::super::{Effect, LiveApp};
use super::drive::{DriveEffect, DriveProblem, DriveState};

/// One folder's read: the folders directly under it and its documents.
#[derive(Debug, Clone)]
pub struct LevelRead {
    pub folders: Result<Vec<DriveFolder>, DriveProblem>,
    pub documents: Result<Vec<DocumentItem>, DriveProblem>,
}

/// Every level read so far: the folders under each parent (`None` is the
/// Drive's root) and the documents in each folder read.
#[derive(Debug, Clone, Default)]
pub struct Levels {
    pub folders: HashMap<Option<DocumentFolderId>, Vec<DriveFolder>>,
    pub documents: HashMap<DocumentFolderId, Vec<DocumentItem>>,
}

impl Levels {
    #[must_use]
    pub fn loaded(&self, id: &DocumentFolderId) -> bool {
        self.folders.contains_key(&Some(id.clone()))
    }

    // Why: only levels reachable from the root are drawn, so a level read
    // under a folder since removed does not surface at the root.
    #[must_use]
    pub fn tree(&self) -> Vec<FolderNode> {
        let mut all: Vec<DriveFolder> = Vec::new();
        let mut seen: HashSet<DocumentFolderId> = HashSet::new();
        let mut queue: Vec<Option<DocumentFolderId>> = vec![None];
        while let Some(parent) = queue.pop() {
            let Some(level) = self.folders.get(&parent) else {
                continue;
            };
            for folder in level {
                if seen.insert(folder.id.clone()) {
                    queue.push(Some(folder.id.clone()));
                    all.push(folder.clone());
                }
            }
        }
        folder_tree(&all)
    }

    #[must_use]
    pub fn documents_in(&self, id: &DocumentFolderId) -> &[DocumentItem] {
        self.documents.get(id).map_or(&[][..], Vec::as_slice)
    }
}

impl DriveState {
    // Why: the tree is drawn once the root has answered; each later level
    // folds into it.
    pub(super) fn refold(&mut self) {
        if self.levels.folders.contains_key(&None) {
            self.browse.folders = DriveLoad::Ready(self.levels.tree());
        }
    }
}

pub(super) fn read_level(app: &mut LiveApp, id: &DocumentFolderId) {
    app.push(Effect::Drive(DriveEffect::Level(id.clone())));
}

// Why: a reload reads every open folder again, so a document made in one
// (a finished drive_create) appears under it and nothing open shuts.
pub(super) fn read_open_levels(app: &mut LiveApp) {
    let open: Vec<DocumentFolderId> = app.drive.browse.expanded.iter().cloned().collect();
    for id in &open {
        read_level(app, id);
    }
}

impl LiveApp {
    pub(in super::super) fn on_level(&mut self, folder: DocumentFolderId, read: LevelRead) {
        match read.folders {
            Ok(folders) => {
                self.drive
                    .levels
                    .folders
                    .insert(Some(folder.clone()), folders);
            },
            Err(problem) => {
                tracing::warn!(?problem, "a Drive folder's subfolders could not be read");
            },
        }
        match read.documents {
            Ok(mut documents) => {
                sort_documents(&mut documents, self.drive.browse.sort);
                self.drive.levels.documents.insert(folder, documents);
            },
            Err(problem) => {
                tracing::warn!(?problem, "a Drive folder's documents could not be read");
            },
        }
        self.drive.refold();
    }
}
