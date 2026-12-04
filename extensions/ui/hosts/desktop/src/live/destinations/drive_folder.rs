//! The Drive's sync folder: the person chooses it in the system's folder
//! dialog, the choice is written to the Drive's own preferences, and the
//! extension's follower starts the sync there only then.
//!
//! Stopping clears the choice; this host offers the sync no default folder, so
//! with none chosen the sync stays off. The sync's figures are read here too.

use std::path::{Path, PathBuf};

use rune::FileDialogResult;
use systemprompt_drive::{DriveStatus, SyncPhase};
use systemprompt_harness::extension::ExtensionSettings;
use systemprompt_harness::members::drive::DriveSettings;
use systemprompt_ui_views::drive::{SyncFolder, SyncIssue, SyncProgress};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::drive::{DriveEffect, DriveProblem, words};

pub const CHOOSE_FOLDER: &str = "Choose the Drive's sync folder";

/// The folder choice as this window holds it: a dialog open or a choice
/// being saved, and why the last one did not hold.
#[derive(Debug, Clone, Copy, Default)]
pub struct FolderState {
    pub choosing: bool,
    pub problem: Option<DriveProblem>,
}

pub fn choose_folder(app: &mut LiveApp) {
    if app.drive.folder.choosing {
        return;
    }
    app.drive.folder = FolderState {
        choosing: true,
        problem: None,
    };
    app.push(Effect::ChooseDriveFolder);
}

pub fn stop_sync(app: &mut LiveApp) {
    if app.drive.folder.choosing {
        return;
    }
    app.drive.folder = FolderState {
        choosing: true,
        problem: None,
    };
    app.push(Effect::Drive(DriveEffect::SetFolder(None)));
}

// Why: the dialog's answer as the Drive reads it; a dialog that could not
// show is a device with nothing to choose a folder with.
pub fn folder_chosen(result: FileDialogResult) -> Result<Option<PathBuf>, DriveProblem> {
    result.map_err(|error| {
        tracing::warn!(%error, "no folder dialog could show for the Drive's sync");
        DriveProblem::NoOpener
    })
}

pub fn save_folder(
    settings: &ExtensionSettings,
    folder: Option<PathBuf>,
) -> Result<(), DriveProblem> {
    settings.set(&DriveSettings { folder }).map_err(|error| {
        tracing::warn!(%error, "the Drive's sync folder could not be saved");
        DriveProblem::Unsaved
    })
}

#[must_use]
pub fn sync_folder(state: FolderState, root: Option<&Path>) -> SyncFolder {
    SyncFolder {
        path: root.map(|p| p.display().to_string()),
        choosing: state.choosing,
        problem: state.problem.map(|p| words(p).to_owned()),
    }
}

impl LiveApp {
    // Why: a folder chosen is saved, and the sync starts once it is; a
    // dialog closed leaves the sync as it was.
    pub(in super::super) fn on_folder_chosen(
        &mut self,
        result: Result<Option<PathBuf>, DriveProblem>,
    ) {
        match result {
            Ok(Some(folder)) => self.push(Effect::Drive(DriveEffect::SetFolder(Some(folder)))),
            Ok(None) => self.drive.folder.choosing = false,
            Err(problem) => {
                self.drive.folder = FolderState {
                    choosing: false,
                    problem: Some(problem),
                }
            },
        }
    }

    pub(in super::super) fn on_folder_set(&mut self, result: Result<(), DriveProblem>) {
        self.drive.folder = FolderState {
            choosing: false,
            problem: result.err(),
        };
    }
}

const SYNC_PROBLEM: &str = "sync-problem";
const SYNC_NAME: &str = "Sync";

pub(crate) fn progress(status: &DriveStatus) -> SyncProgress {
    SyncProgress {
        running: status.phase == SyncPhase::Syncing,
        items: u64::try_from(status.counts.synced).unwrap_or(u64::MAX),
        items_total: None,
        bytes: 0,
        bytes_total: None,
        conflicts: status
            .conflicts
            .iter()
            .map(|c| SyncIssue {
                id: RowRef(c.path.clone()),
                name: c.path.clone(),
                cause: format!("Kept as {}", c.sibling),
            })
            .collect(),
        failures: status
            .problem
            .iter()
            .map(|p| SyncIssue {
                id: RowRef(SYNC_PROBLEM.to_owned()),
                name: SYNC_NAME.to_owned(),
                cause: p.message.clone(),
            })
            .collect(),
    }
}
