//! The composer's place: whatever blocks the conversation (an approval,
//!
//! a question, the review of a reverted session, a notice) takes the composer's
//! place instead of floating over the transcript, one at a time in one order
//! (see `Rank`), with its place in the queue.
//!
//! Every host asks [`composer_slot`] what stands there.
//!
//! The host owns a [`DockState`], the only owner of a pending request: the
//! transcript holds records only. A press or a key never talks to the
//! session here: it hands the host a [`DockIntent`], [`DockState::apply`]
//! draws what it can at once, and the host answers the server and reports
//! back with [`DockState::confirm`], [`DockState::settle`] or
//! [`DockState::refuse`].

mod approval;
mod artifact_action;
mod bindings;
mod frame;
mod keys;
#[cfg(test)]
mod locale_tests;
mod notice;
mod order;
mod question;
mod queue;
mod reason;
mod request;
mod request_notice;
mod request_review;
mod review;
mod slot;
mod state;
mod state_apply;
mod strings;
mod view;

pub use artifact_action::{
    PendingArtifactAction, artifact_action_allow_key, artifact_action_deny_key,
};
pub use bindings::{dock_bindings, dock_bindings_in};
pub use order::Rank;
pub use request::{AnswerPhase, DockFeel, DockRequest, PendingQuestion, option_ref};
pub use request_notice::{Attempt, DockNotice, NoticeKind, SendFailure};
pub use request_review::{PendingReview, ReviewPhase};
pub use slot::{ComposerSlot, SlotFocus, composer_slot};
pub use state::DockState;
pub use view::{DOCK_FOCUS, DOCK_KEY, slot_view};

use crate::transcript::RowRef;

/// What a press or a key in the composer's place asks the host to do.
///
/// A question's option is named by its row (`option_ref`); an approval or a
/// question by its call; a review by its id; a notice by its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockIntent {
    Approve(RowRef),
    Deny {
        row: RowRef,
        feedback: Option<String>,
    },
    Widen(RowRef),
    ConfirmWiden(RowRef),
    CancelWiden(RowRef),
    OpenReason(RowRef),
    CancelReason(RowRef),
    ToggleOption(RowRef),
    Answer(RowRef),
    Dismiss(RowRef),
    Restore(RowRef),
    Retry(NoticeKind),
    SignIn,
    EditDraft,
    DiscardDraft,
    Next,
    Previous,
    BringForward(RowRef),
    ToggleExpand,
    Collapse,
    Expand,
    FocusDock,
}

impl DockIntent {
    // Why: a plain deny, as a constructor the keymap's chords can hold; a
    // deny from the reason stage takes the typed reason in `apply`.
    #[must_use]
    pub const fn deny(row: RowRef) -> Self {
        Self::Deny {
            row,
            feedback: None,
        }
    }
}

/// How a dock hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, DockIntent);

/// The host's lens onto its dock state and its intent handler.
#[derive(Debug)]
pub struct DockHost<S> {
    pub state: fn(&mut S) -> &mut DockState,
    pub send: Dispatch<S>,
}

impl<S> Clone for DockHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for DockHost<S> {}
