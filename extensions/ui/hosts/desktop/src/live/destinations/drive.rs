//! Drive as a destination: the applied instance's Drive browsed by folder,
//! scope and search, a document opened to its preview with its revisions and
//! its comment threads counted, and the local folder sync's progress. Listed
//! in the sidebar while the instance admits the extension; one it does not
//! admit is listed disabled with its reason by [`super::sidebar`]; absent
//! while nothing has said.
//!
//! Browsing is core's screen machine (`Browse`, `folder_tree`,
//! `PreviewText`, `comment_threads`); [`super::drive_model`] reduces it to
//! the rows the page draws. The sync to disk runs only in a folder the person
//! chose for it, never in one picked for them (`services`).

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use systemprompt_drive::view::DocumentItem;
use systemprompt_drive::{DriveStatus, ListQuery};
use systemprompt_harness::client::screen::destinations::{
    DestinationAdmission, ExtensionDestination,
};
use systemprompt_harness::client::screen::drive::{
    Browse, CommentThread, DriveFailure, PreviewText, SortKey,
};
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::client::{
    DriveDetail, DriveFolder, DriveListing, DriveRevision,
};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit};
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::drive::{
    DriveHost, DrivePage, DriveSort, ReplyBox, drive_page, drive_preview_replying,
};
use systemprompt_ui_views::frame::{Destination, SizeClass};

use super::super::{LiveApp, Page};
use super::drive_folder::FolderState;
pub use super::drive_folder::{CHOOSE_FOLDER, folder_chosen};
pub use super::drive_intents::{intent, open};
pub use super::drive_run::run;
use super::drive_threads::{ThreadTarget, ThreadsState};

pub const ID: &str = "drive";
const LABEL: &str = "Drive";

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
}

/// What the Drive page asks the services to do.
#[derive(Debug, Clone)]
pub enum DriveEffect {
    Folders,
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
    Reply { target: ThreadTarget, body: String },
    ResolveThread(ThreadTarget),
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
    Replied {
        target: ThreadTarget,
        result: Result<(), DriveProblem>,
    },
    Resolved {
        target: ThreadTarget,
        result: Result<(), DriveProblem>,
    },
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
pub struct DriveState {
    pub browse: Browse,
    pub search: TextEdit,
    pub open: Option<OpenDocument>,
    pub sync: DriveStatus,
    pub issues_open: bool,
    pub folder: FolderState,
    pub threads: ThreadsState,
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
}

impl DriveState {
    pub(super) fn changed(&mut self) {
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
        DriveProblem::Failed(failure) => match failure {
            DriveFailure::SignedOut => "Sign in again to read the Drive.",
            DriveFailure::Unreachable => "The instance cannot be reached.",
            DriveFailure::NotFound => "The Drive has no such document or folder.",
            DriveFailure::Forbidden | DriveFailure::PersonOnly | DriveFailure::SuggestOnly => {
                "You do not have access to this."
            },
            DriveFailure::Conflict => "The document changed on the instance; read it again.",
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

#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    matches!(&app.page, Page::Destination(id) if id == ID)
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

fn search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.drive.search
}

fn read(app: &LiveApp) -> &DrivePage {
    &app.drive.page
}

fn reply_text(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.drive.threads.reply
}

const HOST: DriveHost<LiveApp> = DriveHost {
    read,
    search,
    send: intent,
};

// Why: the page, and the open document: in the inspector at Wide, in place
// of the page (pushed) otherwise.
#[must_use]
pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<(El, Option<El>)> {
    if !is_open(app) {
        return None;
    }
    let model = &app.drive.page;
    let reply = ReplyBox {
        text: &app.drive.threads.reply,
        edit: reply_text,
    };
    let preview = model
        .preview
        .as_ref()
        .map(|p| drive_preview_replying(t, p, reply, size, intent));
    match preview {
        Some(preview) if size != SizeClass::Wide => Some((preview, None)),
        preview => Some((drive_page(t, model, &app.drive.search, HOST, size), preview)),
    }
}
