//! The parts of the browser's page that say what is in flight or what a
//! change told: the uploads, the move picker's choices, the edit in progress
//! and the notice after a change.

use crate::transcript::RowRef;

/// Where one upload stands.
#[derive(Debug, Clone, PartialEq)]
pub enum UploadState {
    Sending { fraction: f32 },
    Done,
    Failed { cause: String },
}

/// One file on its way to the Drive.
#[derive(Debug, Clone, PartialEq)]
pub struct BrowserUpload {
    pub id: RowRef,
    pub name: String,
    pub state: UploadState,
}

/// A folder the move picker offers, at its depth under the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderChoice {
    pub id: RowRef,
    pub name: String,
    pub depth: u32,
}

/// The edit in progress on the browser, if any.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Editing {
    #[default]
    Idle,
    Rename(RowRef),
    Move {
        items: Vec<RowRef>,
        folders: Vec<FolderChoice>,
    },
}

/// What the browser tells after a change: documents moved to the trash,
/// which one press brings back (`name` is the first's), or why a change did
/// not hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserNotice {
    Trashed {
        items: Vec<RowRef>,
        name: String,
        // Why: the rows of the same press that could not be moved, told
        // beside the ones that were so the way back stays offered.
        skipped: usize,
    },
    Failed {
        verb: NoticeVerb,
        cause: String,
    },
    // Why: a change that did not hold, told in the host's own words.
    Told {
        title: String,
        cause: String,
    },
    // Why: a document was left while the instance still owed the session's
    // last changes; Retry joins it again and leaves.
    Unsaved {
        cause: String,
    },
}

/// The change a failure met.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeVerb {
    Rename,
    Move,
    Trash,
    Restore,
    Copy,
    NewFolder,
    // Why: the instance offers no trash for a folder, so a press on one says
    // so instead of doing nothing.
    TrashFolder,
}
