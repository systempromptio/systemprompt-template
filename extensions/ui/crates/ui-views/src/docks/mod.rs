//! The docks: what a run waits on the person for, drawn above the composer
//! in the reading column and faded in on arrival.
//! An approval request is the transcript's own approval card, whole: its
//! facts, its buttons, its keys and its "always allow" step are the card's,
//! so a request reads and answers the same in the dock and in the
//! transcript. A question lists its options as one focus group. An answer is
//! drawn in flight until the server confirms it; a confirmed approval takes
//! its place in its transcript row, and a refused one returns to asking
//! with its cause and the next step. The requests behind the head are
//! rows that bring one forward. At Compact the dock is a bottom sheet that a
//! drag down or Escape lowers to its grabber.
//!
//! The host owns a [`DockState`] and lends the view a [`DockHost`]. A press
//! or a key never talks to the session here: it hands the host a
//! [`DockIntent`], and the host answers the server and reports back with
//! [`DockState::confirm`] or [`DockState::refuse`].

mod approval;
mod bindings;
mod keys;
mod order;
mod question;
mod queue;
mod request;
mod state;
mod strings;
mod view;

pub use bindings::dock_bindings;
pub use request::{AnswerPhase, DockFeel, DockRequest, PendingQuestion, option_ref};
pub use state::DockState;
pub use view::{DOCK_FOCUS, DOCK_KEY, dock, with_composer};

use crate::transcript::{RowRef, TranscriptIntent};

/// What a press or a key in a dock asks the host to do. A question's option
/// is named by its row (`option_ref`); everything else by its call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockIntent {
    Approve(RowRef),
    Deny(RowRef),
    Widen(RowRef),
    ConfirmWiden(RowRef),
    CancelWiden(RowRef),
    ToggleOption(RowRef),
    Answer(RowRef),
    Dismiss(RowRef),
    BringForward(RowRef),
    Collapse,
    Expand,
    FocusDock,
}

impl DockIntent {
    // Why: the dock reuses the transcript's approval card, whose buttons send
    // transcript intents; the host's card handler turns them into these.
    #[must_use]
    pub fn from_card(intent: TranscriptIntent) -> Option<Self> {
        match intent {
            TranscriptIntent::Approve(call) => Some(Self::Approve(call)),
            TranscriptIntent::Deny(call) | TranscriptIntent::DenyWithFeedback(call, _) => {
                Some(Self::Deny(call))
            },
            TranscriptIntent::AlwaysAllow(call) => Some(Self::Widen(call)),
            TranscriptIntent::CancelAlways(call) => Some(Self::CancelWiden(call)),
            TranscriptIntent::ApproveAlways(call) => Some(Self::ConfirmWiden(call)),
            _ => None,
        }
    }
}

/// How a dock hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, DockIntent);

/// The host's lens onto its dock state, its intent handler, and the handler
/// the reused approval card's buttons call (which forwards through
/// [`DockIntent::from_card`]).
pub struct DockHost<S> {
    pub state: fn(&mut S) -> &mut DockState,
    pub send: Dispatch<S>,
    pub card: crate::transcript::Dispatch<S>,
}

impl<S> Clone for DockHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for DockHost<S> {}
