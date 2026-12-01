//! The transcript drawn from core's session model: the conversation in a
//! centred reading column, streamed replies, reasoning, tool calls that open
//! in place, approvals resolved inline, errors with their way forward, and
//! the loading, failed and offline states.
//!
//! The host owns a [`TranscriptState`] (core's rows plus what the reader has
//! opened) and lends the view a [`TranscriptHost`]: how to read it, how to
//! write the reader's position, and where intents go. A press never changes
//! the session here; it hands the host a [`TranscriptIntent`].

mod actions;
mod approval;
mod approval_facts;
mod approval_frame;
mod approval_model;
mod approval_parts;
mod bindings;
mod body;
mod clock;
mod message;
mod meta;
mod offline;
mod row;
mod rows;
mod state;
mod states;
mod stream_line;
mod strings;
mod tool;
mod viewport;

pub use approval::{approval_card, approval_card_in, approval_card_with};
pub use approval_frame::{CardFrame, DenyFeedback};
pub use approval_model::{ApprovalDecision, ApprovalFacts, ApprovalPhase, PendingApproval};
pub use bindings::{Binding, IntoMake, Make, Reach, chord, palette, transcript_bindings};
pub use row::{Reading, reading, set_reading};
pub use rows::{Row, RowKind, Source, ToolRow, TranscriptRows, rows_from};
pub use state::{Load, Saved, ShapeKind, ShapeRow, TranscriptState};
pub use strings::{explain, tokens as tokens_words};
pub use viewport::{TRANSCRIPT_KEY, transcript};

/// A row of the transcript by its key, or an approval by its call id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RowRef(pub String);

impl RowRef {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What a press in the transcript asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranscriptIntent {
    ToggleRow(RowRef),
    Approve(RowRef),
    Deny(RowRef),
    // Why: Deny with the reason typed on a phone's card; `None` when blank.
    DenyWithFeedback(RowRef, Option<String>),
    AlwaysAllow(RowRef),
    CancelAlways(RowRef),
    ApproveAlways(RowRef),
    Retry(RowRef),
    JumpToEnd,
    LoadEarlier,
    RetryLoad,
    // Why: copy a message's text to the clipboard, by the message's id.
    CopyMessage(RowRef),
    // Why: revert the session to before a user message, by its id; the
    // host asks the person to confirm first.
    RevertTo(RowRef),
}

/// How the transcript hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, TranscriptIntent);

/// The host's lenses onto its transcript state and its intent handler. Plain
/// functions, so the list's row builders can hold them without borrowing.
pub struct TranscriptHost<S> {
    pub read: fn(&S) -> &TranscriptState,
    pub write: fn(&mut S) -> &mut TranscriptState,
    pub send: Dispatch<S>,
}

impl<S> Clone for TranscriptHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for TranscriptHost<S> {}
