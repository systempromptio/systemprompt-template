//! The sync as the Drive draws it, whichever page holds it: the line of
//! figures, the problem rows under it and the sync folder's line. A press
//! never changes the sync here; it hands the page a [`SyncAct`], which the
//! page turns into its own intent.

mod folder;
mod issues;
mod line;

use crate::transcript::RowRef;

pub use folder::FOLDER_KEY;
pub(super) use folder::folder_line;
pub use line::SYNC_KEY;
pub(super) use line::{Tray, sync_line};

/// What a press on the sync line or its folder asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum SyncAct {
    Retry,
    ToggleIssues,
    Resolve(RowRef),
    ChooseFolder,
    Stop,
}

impl From<SyncAct> for super::DriveIntent {
    fn from(act: SyncAct) -> Self {
        match act {
            SyncAct::Retry => Self::RetrySync,
            SyncAct::ToggleIssues => Self::ToggleSyncIssues,
            SyncAct::Resolve(row) => Self::Resolve(row),
            SyncAct::ChooseFolder => Self::ChooseSyncFolder,
            SyncAct::Stop => Self::StopSync,
        }
    }
}
