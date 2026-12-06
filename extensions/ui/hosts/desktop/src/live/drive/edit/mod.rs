//! The open text document edited in place over core's collab routes.
//!
//! Opening a text document for someone who may edit joins its live session:
//! a replica opened from the join's snapshot backs the editor kit's
//! `BlockEditor`, drawn in the workspace body under the editor's chrome
//! with the session's notice, who else is here and where their carets are.
//! The pure [`CollabSession`] decides; this module carries its effects:
//! each edit goes `take_ops` to the replica to an update the session posts,
//! each arrival is imported and the editor refreshed, and every timer the
//! session asks for comes back as [`EditEvent::Due`]. The runner carries
//! the client calls as [`EditEffect`]s and answers with [`EditEvent`]s.

mod apply;
mod channel;
mod chrome;
mod draw;
mod follow;
mod intents;
mod leave;
mod live;
mod menus;
mod presence;
mod run;
mod transport;
mod wire;

use std::time::Duration;

use systemprompt_drive::client::{CollabApplied, CollabJoinMode, CollabJoined, CollabLiveEvent};
use systemprompt_drive::collab::markdown;
use systemprompt_drive::collab::session::{CollabPushRefusal, CollabSession};
use systemprompt_identifiers::{DocumentEditSessionId, DocumentId};
use systemprompt_models::documents::{AwarenessCursor, AwarenessState};
use systemprompt_ui_sections::drive::DriveProblem as SectionProblem;
use systemprompt_ui_views::components::anchored_popover::AnchoredState;
use systemprompt_ui_views::components::editor::{BlockEditor, EditDoc};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::editor::EditorChrome;

pub use draw::{editing_in, framed_desk};
pub use follow::flush;
pub use intents::{collab_intent, editor_intent, mode_intent};
pub use leave::retry as retry_leave;
pub use live::LiveEdit;
pub use presence::{DeskPresence, desk_due, desk_heard, desk_moved};
pub use run::{on_event, run};
pub(crate) use transport::{Leaving, carry};
pub(crate) use wire::{level, signal};

// Why: the kit keys its rows and field by this id.
const EDITOR_ID: &str = "drive-doc";

/// What the edit session asks of the Drive client.
#[derive(Debug, Clone)]
pub enum EditEffect {
    // Why: `generation` names the session that asked; its answer echoes it.
    Join {
        id: DocumentId,
        mode: CollabJoinMode,
        generation: u64,
    },
    // Why: `version` is the replica's version vector as the update leaves.
    Push {
        id: DocumentId,
        session: DocumentEditSessionId,
        version: Vec<u8>,
        update: Vec<u8>,
        generation: u64,
    },
    OpenLive(DocumentId),
    CloseLive(DocumentId),
    Awareness {
        id: DocumentId,
        state: AwarenessState,
    },
    Cursor {
        id: DocumentId,
        session: DocumentEditSessionId,
        cursor: AwarenessCursor,
    },
    Leave {
        id: DocumentId,
        session: DocumentEditSessionId,
    },
    // Why: the session's clock reading `at` falls due after `after`; a
    // probe asks whether the instance answers again after going offline.
    Wake {
        id: DocumentId,
        at: u64,
        after: Duration,
        probe: bool,
        generation: u64,
    },
}

/// Why a join did not answer a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinRefusal {
    Forbidden,
    Failed,
    Unreachable,
}

/// Why a post was not applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushFailure {
    Refused(CollabPushRefusal),
    Unreachable,
}

/// What the Drive client answered the edit session.
#[derive(Debug, Clone)]
pub enum EditEvent {
    Joined {
        id: DocumentId,
        generation: u64,
        result: Result<Box<CollabJoined>, JoinRefusal>,
    },
    Pushed {
        id: DocumentId,
        generation: u64,
        result: Result<CollabApplied, PushFailure>,
    },
    // Why: `None` once the live channel has ended.
    Live {
        id: DocumentId,
        event: Option<CollabLiveEvent>,
    },
    Due {
        id: DocumentId,
        at: u64,
        probe: bool,
        generation: u64,
    },
    Left {
        id: DocumentId,
        result: Result<(), SectionProblem>,
    },
}

impl EditEvent {
    #[must_use]
    pub const fn document(&self) -> &DocumentId {
        match self {
            Self::Joined { id, .. }
            | Self::Pushed { id, .. }
            | Self::Live { id, .. }
            | Self::Due { id, .. }
            | Self::Left { id, .. } => id,
        }
    }

    // Why: the session an answer belongs to; the live channel is closed
    // with its session and a leave is matched by `leaving`, so neither has one.
    #[must_use]
    pub const fn generation(&self) -> Option<u64> {
        match self {
            Self::Joined { generation, .. }
            | Self::Pushed { generation, .. }
            | Self::Due { generation, .. } => Some(*generation),
            Self::Live { .. } | Self::Left { .. } => None,
        }
    }
}

/// The editor, its chrome and the live session of the open document.
pub struct DocEdit {
    pub editor: BlockEditor,
    pub chrome: EditorChrome,
    pub bubble: AnchoredState,
    pub link: AnchoredState,
    pub address: TextEdit,
    pub live: Option<LiveEdit>,
    // Why: the document the reader switched to Read on; it is not joined
    // again until they choose Edit.
    pub reading: Option<DocumentId>,
    // Why: a document left after updates were sent, until the leave answers;
    // one whose leave was refused, with the reason; and one Retry joins
    // again to leave.
    pub leaving: Option<DocumentId>,
    pub unsaved: Option<(DocumentId, SectionProblem)>,
    pub retrying: Option<DocumentId>,
    // Why: how many sessions this window has started; each takes the next
    // as its generation.
    pub(super) generations: u64,
    // Why: the word before the caret when the menus last followed it.
    word: String,
}

systemprompt_ui_views::components::opaque_debug!(DocEdit);

impl Default for DocEdit {
    fn default() -> Self {
        Self {
            editor: BlockEditor::new(EDITOR_ID, EditDoc::new(Vec::new()), Locale::default()),
            chrome: EditorChrome::default(),
            bubble: AnchoredState::default(),
            link: AnchoredState::default(),
            address: TextEdit::default(),
            live: None,
            reading: None,
            leaving: None,
            unsaved: None,
            retrying: None,
            generations: 0,
            word: String::new(),
        }
    }
}

// Why: the session, its replica and its editor belong to the one window
// that joined; a copy of the Drive's state starts with none, as if the
// document had not been opened for editing.
impl Clone for DocEdit {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl DocEdit {
    #[must_use]
    pub fn session(&self) -> Option<&CollabSession> {
        self.live.as_ref().map(|l| &l.session)
    }

    // Why: what the session holds now, written as Markdown in core's
    // dialect, while this document is joined; the last read misses what was
    // typed since.
    #[must_use]
    pub fn live_markdown(&self, id: &DocumentId) -> Option<String> {
        self.live.as_ref().filter(|l| &l.id == id)?;
        self.joined_markdown()
    }

    pub(super) fn joined_markdown(&self) -> Option<String> {
        let replica = self.live.as_ref()?.source.as_ref()?.replica();
        match markdown::write(&replica.read_document()) {
            Ok(markdown) => Some(markdown),
            Err(error) => {
                tracing::warn!(%error, "the live document has no Markdown source");
                None
            },
        }
    }
}
