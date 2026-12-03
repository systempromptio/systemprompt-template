//! The Drive as a page in the main area:
//!
//! the path as breadcrumbs, the folder tree with documents under each open
//! folder, search and sort, the sync's progress as plain figures, and the open
//! document's preview, which the frame shows in the inspector (Wide), an
//! overlay (Regular) or a pushed page (Compact).
//!
//! The host owns a [`DrivePage`] and lends the view a [`DriveHost`]: how to
//! read it, where the search text lives and where intents go. A press never
//! changes the Drive here; it hands the host a [`DriveIntent`].

mod bindings;
pub mod browser;
mod crumbs;
mod lines;
pub mod live_page;
mod marks;
mod model;
mod page;
mod preview;
mod proposal;
mod proposal_model;
mod proposal_review;
mod row;
pub mod section;
pub mod share;
pub(crate) mod states;
mod strings;
mod sync;
mod threads;
mod tree;
pub mod workspace;

pub use bindings::{drive_bindings, drive_bindings_in};
pub(crate) use lines::{dated, pair};
pub use model::{
    CommentLine, Crumb, DriveEntry, DrivePage, DrivePreview, DriveRead, DriveSort, EntryKind,
    EntrySync, PreviewBody, PreviewThreads, RevisionLine, SyncFolder, SyncIssue, SyncProgress,
    ThreadAct, ThreadLine, When,
};
pub use page::{DRIVE_KEY, drive_page};
pub use preview::{MEASURE as PREVIEW_MEASURE, PREVIEW_HEADING_KEY, drive_preview};
pub use proposal::{ProposalCard, ProposalLine, ProposalLineKind, ProposalState, proposals};
pub use row::{entry_key, height as row_height, target as touch_target};
pub(crate) use strings::ago as ago_words;
pub use strings::{PROPOSAL_DECLINED, PROPOSAL_LANDED};
pub use sync::{FOLDER_KEY, SYNC_KEY};
pub use threads::{REPLY_KEY, ReplyBox, THREADS_KEY, drive_preview_replying};
pub use tree::TREE_KEY;

use systemprompt_ui_components::reference::Reference;
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// What a press or a key on the Drive page asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveIntent {
    Open(RowRef),
    ToggleFolder(RowRef),
    OpenCrumb(RowRef),
    ClosePreview,
    CycleSort,
    Search,
    ClearSearch,
    LoadMore,
    RetryLoad,
    RetrySync,
    ToggleSyncIssues,
    Resolve(RowRef),
    OpenInBrowser(RowRef),
    // Why: the row is the document whose proposals the person reviews on
    // the instance's own page, signed in as themselves.
    ReviewInBrowser(RowRef),
    // Why: the row is the proposal's id; the host knows the document in view
    // and answers it as the person the host designates for the act.
    AcceptProposal(RowRef),
    RejectProposal(RowRef),
    AskForAccess,
    ChooseSyncFolder,
    StopSync,
    ReplyTo(RowRef),
    SendReply,
    CancelReply,
    ResolveThread(RowRef),
    OpenReference(Reference),
}

/// How a Drive view hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, DriveIntent);

/// The host's lenses onto its Drive state and its intent handler. Plain
/// functions, so the tree's row builders can hold them without borrowing.
#[derive(Debug)]
pub struct DriveHost<S> {
    pub read: fn(&S) -> &DrivePage,
    pub search: for<'a> fn(&'a mut S) -> &'a mut TextEdit,
    pub send: Dispatch<S>,
}

impl<S> Clone for DriveHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for DriveHost<S> {}

#[cfg(test)]
#[path = "locale_tests.rs"]
mod locale_tests;
