//! What the screens draw: plain data with string ids and words, built from
//! the client snapshots by [`crate::bind`] and from fixtures by tests. No core
//! type reaches a view.

mod library;
mod queue;
mod schedules;
mod talk;

pub use library::{
    CommentLine, DocRow, DocumentModel, DocumentsModel, InboxModel, InboxRow, PreferencesModel,
    PushLine, PushRegistration, ThemeWord,
};
pub use queue::{
    ApprovalRow, ApprovalsModel, DecidedRow, EventLine, RunDetailModel, RunRow, RunScope,
    RunsModel, StartDraft, StartOutcome, Tone,
};
pub use schedules::{ScheduleDraft, ScheduleNote, ScheduleRow, SchedulesModel};
pub use talk::{
    Camera, ChatLine, ChatModel, HeldCard, HistoryModel, HomeModel, SessionRow, SignInProblem,
    SignInStage, Suggestion,
};

use chrono::{DateTime, Utc};

use crate::route::Destination;

/// Where a list or a detail is, as every screen draws it:
///
/// a skeleton with the content's geometry, an empty state with the next action,
/// the content, the content with when and why it is stale, or the cause with a
/// retry.
///
/// A network fault is `offline`: a state with a retry, not an error.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ListPhase {
    #[default]
    Loading,
    Empty,
    Content,
    Waiting,
    Stale {
        since: DateTime<Utc>,
        why: String,
    },
    Error {
        cause: String,
        offline: bool,
    },
}

impl ListPhase {
    // Why: whether rows are drawn: the content, an action in flight over it, or
    // stale content.
    #[must_use]
    pub const fn shows_rows(&self) -> bool {
        matches!(self, Self::Content | Self::Waiting | Self::Stale { .. })
    }
}

/// The one connection strip under the title.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Connection {
    #[default]
    Online,
    Reconnecting {
        attempt: u32,
    },
    Offline,
    Stale {
        since: DateTime<Utc>,
        why: String,
    },
}

/// The features the signed-in instance admits on this phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags a host sets one by one"
)]
pub struct Admitted {
    pub chat: bool,
    pub runs: bool,
    pub approvals: bool,
    pub inbox: bool,
    pub documents: bool,
    pub preferences: bool,
}

impl Admitted {
    pub const ALL: Self = Self {
        chat: true,
        runs: true,
        approvals: true,
        inbox: true,
        documents: true,
        preferences: true,
    };

    #[must_use]
    pub const fn admits(self, destination: Destination) -> bool {
        match destination {
            Destination::Approvals => self.approvals,
            Destination::Inbox => self.inbox,
            Destination::Runs | Destination::Schedules => self.runs,
            Destination::Documents => self.documents,
            Destination::Preferences => self.preferences,
        }
    }

    // Why: the drawer's foot: one row per admitted destination, in fixed order.
    #[must_use]
    pub fn destinations(self) -> Vec<Destination> {
        Destination::ALL
            .into_iter()
            .filter(|destination| self.admits(*destination))
            .collect()
    }
}
