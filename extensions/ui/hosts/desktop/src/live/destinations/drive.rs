//! Drive as a destination: the applied instance's Drive browsed by folder,
//!
//! scope and search, a document opened to its preview with its revisions and
//! its comment threads counted, and the local folder sync's progress.
//!
//! Listed in the sidebar while the instance admits the extension; one it does
//! not admit is listed disabled with its reason by [`super::sidebar`]; absent
//! while nothing has said.
//!
//! Browsing is core's screen machine (`Browse`, `folder_tree`,
//! `PreviewText`, `comment_threads`); [`super::drive_model`] reduces it to
//! the rows the page draws. The sync to disk runs only in a folder the person
//! chose for it, never in one picked for them (`services`). The list and a
//! document opened from it are drawn in the working pane (`work::view`).

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use systemprompt_drive::view::DocumentItem;
use systemprompt_drive::{DriveStatus, ListQuery};
use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_models::documents::client::{
    DriveDetail, DriveFolder, DriveListing, DriveRevision,
};
use systemprompt_ui_screens::build::destinations::{DestinationAdmission, ExtensionDestination};
use systemprompt_ui_screens::build::drive::{
    Browse, CommentThread, DriveFailure, PreviewText, SortKey,
};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::drive::{DrivePage, DriveSort};
use systemprompt_ui_views::frame::Destination;
use systemprompt_ui_views::frame::work::DestinationView;

use super::super::{LiveApp, work};
use super::drive_folder::FolderState;
pub use super::drive_folder::{CHOOSE_FOLDER, folder_chosen};
pub use super::drive_intents::{intent, read};
use super::drive_levels::{LevelRead, Levels};
pub(crate) use super::drive_run::problem as drive_problem;
pub use super::drive_run::run;

pub const ID: &str = "drive";
pub(crate) const LABEL: &str = "Drive";

/// Why a Drive read did not answer: the Drive withheld (no applied instance
/// enables it), or the instance's answer reduced by core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveProblem {
    Withheld,
    Failed(DriveFailure),
    // Why: the system had nothing to open a link or a folder with.
    NoOpener,
    // Why: the chosen sync folder could not be written to the preferences.
    Unsaved,
    // Why: the instance answered 410: the document's file is gone from its
    // storage and only an administrator can restore it.
    MissingFile,
    // Why: an answer core names no failure for, kept with its status.
    Status(u16),
}

/// What the Drive page asks the services to do.
#[derive(Debug, Clone)]
pub enum DriveEffect {
    Folders,
    // Why: the folders and documents directly in one folder; the instance
    // lists one level per read.
    Level(DocumentFolderId),
    // Why: `generation` is the browse's read it answers, so an answer to a
    // superseded read is dropped.
    Documents { generation: u64, query: ListQuery },
    Preview(DocumentId),
    // Why: `None` is the Drive's own page on the instance.
    OpenInBrowser(Option<DocumentId>),
    // Why: the sync folder holding a conflict's two copies, shown in the
    // system's file manager.
    Reveal(PathBuf),
    SyncNow,
    // Why: the sync folder the person chose, written to the Drive's
    // preferences; `None` clears it and the sync stops.
    SetFolder(Option<PathBuf>),
}

/// The open document's reads, each settled on its own.
#[derive(Debug, Clone)]
pub struct PreviewRead {
    pub detail: Result<DriveDetail, DriveProblem>,
    pub text: Result<PreviewText, DriveProblem>,
    pub revisions: Result<Vec<DriveRevision>, DriveProblem>,
    pub threads: Result<Vec<CommentThread>, DriveProblem>,
}

/// What comes back: the folders, a page of documents, the open document and
/// the sync's status.
#[derive(Debug, Clone)]
pub enum DriveEvent {
    Folders(Result<Vec<DriveFolder>, DriveProblem>),
    Level {
        folder: DocumentFolderId,
        read: Box<LevelRead>,
    },
    Documents {
        generation: u64,
        result: Result<DriveListing, DriveProblem>,
    },
    Preview {
        id: DocumentId,
        read: Box<PreviewRead>,
    },
    Sync(DriveStatus),
    Opened(Result<(), DriveProblem>),
    // Why: the folder dialog's answer: a folder, `None` when the person
    // closed it, or why no dialog could show.
    FolderChosen(Result<Option<PathBuf>, DriveProblem>),
    FolderSet(Result<(), DriveProblem>),
}

/// The open document as this window holds it.
#[derive(Debug, Clone)]
pub struct OpenDocument {
    pub id: DocumentId,
    pub name: String,
    pub read: Option<PreviewRead>,
}

/// The Drive as this window holds it.
#[derive(Debug, Clone, Default)]
// Why: lint-ok: core-duplicate the desktop window's Drive state, not the HTTP drive handler state
pub struct DriveState {
    pub browse: Browse,
    pub search: TextEdit,
    pub open: Option<OpenDocument>,
    pub sync: DriveStatus,
    pub issues_open: bool,
    pub folder: FolderState,
    // Why: every folder level read so far, the tree's source.
    pub levels: Levels,
    // Why: the documents of the last listing that answered, and when, drawn
    // marked stale after a later read failed.
    pub held: Vec<DocumentItem>,
    pub saved: Option<DateTime<Utc>>,
    // Why: why the latest read failed, cleared by the next that answers.
    pub problem: Option<DriveProblem>,
    // Why: the tree's rows change version on every change, so the virtual
    // list redraws them.
    pub version: u64,
    // Why: what the page draws, rebuilt after every change; the tree's rows
    // read it through the host's lens while they draw.
    pub page: DrivePage,
    // Why: the browser's and workspace's client calls, uploads and watch.
    pub actions: crate::live::drive::actions::DriveActions,
    // Why: the browser's, workspace's, share panel's and tabs' own state.
    pub ui: crate::live::drive::ui::DriveUi,
    pub section: systemprompt_ui_sections::drive::DriveState,
    pub session: crate::live::drive::port::DriveSession,
}

impl DriveState {
    pub(super) const fn changed(&mut self) {
        self.version = self.version.wrapping_add(1);
    }
}

#[must_use]
pub const fn sort_of(sort: SortKey) -> DriveSort {
    match sort {
        SortKey::Updated => DriveSort::Updated,
        SortKey::Name => DriveSort::Name,
        SortKey::Size => DriveSort::Size,
    }
}

#[must_use]
pub const fn key_of(sort: DriveSort) -> SortKey {
    match sort {
        DriveSort::Updated => SortKey::Updated,
        DriveSort::Name => SortKey::Name,
        DriveSort::Size => SortKey::Size,
    }
}

#[must_use]
pub const fn words(problem: DriveProblem) -> &'static str {
    match problem {
        DriveProblem::Withheld => "No instance that enables the Drive is applied to this device.",
        DriveProblem::NoOpener => "This device has nothing to open it with.",
        DriveProblem::Unsaved => "The sync folder could not be saved on this device.",
        DriveProblem::MissingFile => {
            "This file's contents are missing on the instance. An administrator must restore it."
        },
        DriveProblem::Status(_) => "The instance's answer could not be read.",
        DriveProblem::Failed(failure) => match failure {
            DriveFailure::SignedOut => "Sign in again to read the Drive.",
            DriveFailure::Unreachable => "The instance cannot be reached.",
            DriveFailure::NotFound => "The Drive has no such document or folder.",
            DriveFailure::Forbidden => "You do not have access to this.",
            DriveFailure::PersonOnly => "Only a person can do this; an agent is refused it.",
            DriveFailure::SuggestOnly => "An agent may only suggest changes to this, not edit it.",
            DriveFailure::Conflict => {
                "The instance refused this as a clash: the name may be taken or the document changed; check and try again."
            },
            DriveFailure::Cancelled => "The read was cancelled.",
            DriveFailure::Invalid => "The instance refused the request as invalid.",
            DriveFailure::Failed => "The instance's answer could not be read.",
        },
    }
}

pub(super) fn admission(app: &LiveApp) -> DestinationAdmission {
    app.admissions
        .model()
        .entries
        .iter()
        .find(|e| e.destination == ExtensionDestination::Drive)
        .map_or(DestinationAdmission::Unstated, |e| e.admission)
}

#[must_use]
pub fn admitted(app: &LiveApp) -> bool {
    admission(app) == DestinationAdmission::Admitted
}

// Why: the Drive shows in the working pane, its list or a document.
#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    work::shows(app, DestinationView::Drive)
}

// Why: the sidebar's entry while the instance admits the Drive; one it does
// not admit is listed disabled by the shared sidebar.
#[must_use]
pub fn entry(app: &LiveApp) -> Option<Destination> {
    if !admitted(app) {
        return None;
    }
    Some(Destination {
        id: ID.to_owned(),
        label: LABEL.to_owned(),
        icon: &glyphs::FOLDER,
        count: None,
        selected: is_open(app),
        unavailable: None,
    })
}
