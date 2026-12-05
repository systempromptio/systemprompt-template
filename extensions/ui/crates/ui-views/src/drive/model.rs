//! What the Drive page draws, as the host hands it over. Core's Drive screen
//! model (`client::screen::drive`) is built only with the device
//! composition, which this workspace does not link, so the host reduces it
//! to these rows: the folder tree already flattened as core's
//! `folder_rows` flattens it, with the documents of each open folder under
//! it, the path, the read's state, the sync and the open preview.

use systemprompt_screens::states::{ScreenState, ScreenStates};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_screens::destinations::DestinationAdmission;

use crate::transcript::RowRef;

/// A folder or a document in the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Folder,
    Markdown,
    Text,
    Code,
    Image,
    Other,
}

impl EntryKind {
    #[must_use]
    pub const fn is_folder(self) -> bool {
        matches!(self, Self::Folder)
    }
}

/// Where one entry stands against the local sync folder.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum EntrySync {
    #[default]
    Synced,
    Syncing,
    Pending,
    Conflict,
    Failed {
        cause: String,
    },
    CloudOnly,
}

/// One visible row of the tree: a folder at its depth, open or shut, or a
/// document inside an open folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveEntry {
    pub id: RowRef,
    pub name: String,
    pub kind: EntryKind,
    pub depth: u32,
    pub has_children: bool,
    pub expanded: bool,
    pub access: Option<String>,
    pub modified: When,
    pub sync: EntrySync,
}

/// A time as a list shows it (relative) and as a label reads it (absolute).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct When {
    pub ago_ms: i64,
    pub absolute: String,
}

/// One step of the path from the Drive's root to the open folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    pub id: RowRef,
    pub name: String,
}

/// The order of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DriveSort {
    #[default]
    Updated,
    Name,
    Size,
}

impl DriveSort {
    pub const ALL: [Self; 3] = [Self::Updated, Self::Name, Self::Size];

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Updated => Self::Name,
            Self::Name => Self::Size,
            Self::Size => Self::Updated,
        }
    }
}

/// Where the page's read stands. `Offline` with a saved time shows what was
/// saved, marked with when.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DriveRead {
    #[default]
    Loading,
    Ready,
    Failed {
        cause: String,
    },
    Offline {
        saved: Option<String>,
    },
    Denied {
        rule: Option<String>,
    },
}

/// The sync's progress as figures: `total` and `bytes_total` are known
/// only once the sync has listed what it will move.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncProgress {
    pub running: bool,
    pub items: u64,
    pub items_total: Option<u64>,
    pub bytes: u64,
    pub bytes_total: Option<u64>,
    pub conflicts: Vec<SyncIssue>,
    pub failures: Vec<SyncIssue>,
}

/// One document the sync could not settle and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncIssue {
    pub id: RowRef,
    pub name: String,
    pub cause: String,
}

/// What a preview shows of the document's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewBody {
    Loading,
    Markdown { source: String, truncated: bool },
    Text(String),
    None,
    Failed { cause: String },
}

/// One revision in a preview's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionLine {
    pub id: RowRef,
    pub label: String,
    pub by: String,
    pub when: When,
}

/// One comment in a thread: who wrote it, what, and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentLine {
    pub id: RowRef,
    pub author: String,
    pub body: String,
    pub when: When,
}

/// Where a press on a thread stands: nothing sent, one in flight, or one
/// the instance refused, with why.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ThreadAct {
    #[default]
    Idle,
    Sending,
    Refused {
        cause: String,
    },
}

/// One comment thread: its first comment and the replies under it, in
/// order, and where a reply or a resolve on it stands. `replying` opens
/// the reply field under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadLine {
    pub id: RowRef,
    pub comments: Vec<CommentLine>,
    pub resolved: bool,
    pub replying: bool,
    pub reply: ThreadAct,
    pub resolve: ThreadAct,
}

/// The open document's comment threads as the read stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PreviewThreads {
    #[default]
    Loading,
    Ready(Vec<ThreadLine>),
    Failed {
        cause: String,
    },
}

/// The open document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrivePreview {
    pub id: RowRef,
    pub name: String,
    pub kind: EntryKind,
    pub body: PreviewBody,
    pub facts: Vec<(String, String)>,
    pub revisions: Vec<RevisionLine>,
    pub threads: PreviewThreads,
    pub locale: Locale,
}

/// The folder the sync keeps the Drive in on this device:
///
/// `path` once the person chose one, `choosing` while the system's folder
/// dialog is open or the choice is being saved, and why the last choice did not
/// hold.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncFolder {
    pub path: Option<String>,
    pub choosing: bool,
    pub problem: Option<String>,
}

/// Everything the Drive page draws. `admission` is the instance's
/// statement for the Drive; one it does not admit says why in one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrivePage {
    pub admission: DestinationAdmission,
    pub read: DriveRead,
    pub path: Vec<Crumb>,
    pub entries: Vec<DriveEntry>,
    pub version: u64,
    pub selected: Option<RowRef>,
    pub sort: DriveSort,
    pub searching: bool,
    pub more: bool,
    pub sync: SyncProgress,
    pub issues_open: bool,
    pub preview: Option<DrivePreview>,
    pub folder: SyncFolder,
    // Why: Ask for access is drawn only where the host can send the ask.
    pub ask: bool,
    pub locale: Locale,
}

// Why: an instance that has said nothing yet opens the Drive as before.
impl Default for DrivePage {
    fn default() -> Self {
        Self {
            admission: DestinationAdmission::Unstated,
            read: DriveRead::default(),
            path: Vec::new(),
            entries: Vec::new(),
            version: 0,
            selected: None,
            sort: DriveSort::default(),
            searching: false,
            more: false,
            sync: SyncProgress::default(),
            issues_open: false,
            preview: None,
            folder: SyncFolder::default(),
            ask: true,
            locale: Locale::En,
        }
    }
}

impl ScreenStates for DrivePage {
    const STATES: &'static [ScreenState] = &[
        ScreenState::Loading,
        ScreenState::Empty,
        ScreenState::Partial,
        ScreenState::Error,
        ScreenState::Offline,
        ScreenState::Stale,
        ScreenState::Denied,
        ScreenState::Ready,
    ];

    fn screen_state(&self) -> ScreenState {
        match &self.read {
            DriveRead::Loading => ScreenState::Loading,
            DriveRead::Failed { .. } => ScreenState::Error,
            DriveRead::Denied { .. } => ScreenState::Denied,
            DriveRead::Offline { saved: Some(_) } if !self.entries.is_empty() => ScreenState::Stale,
            DriveRead::Offline { .. } => ScreenState::Offline,
            DriveRead::Ready if self.entries.is_empty() => ScreenState::Empty,
            DriveRead::Ready if self.more => ScreenState::Partial,
            DriveRead::Ready => ScreenState::Ready,
        }
    }
}
