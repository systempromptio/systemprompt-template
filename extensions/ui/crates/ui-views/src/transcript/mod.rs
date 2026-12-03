//! The transcript drawn from core's session model:
//!
//! the conversation in a centred reading column, streamed replies, reasoning,
//! tool calls that open in place, errors with their way forward, and the
//! loading, failed and offline states.
//!
//! A request waiting on the person is never drawn here: it takes the composer's
//! place (see `crate::docks`), its call carries a quiet waiting line that leads
//! to it, and once settled the call keeps a record.
//!
//! The host owns a [`TranscriptState`] (core's rows plus what the reader has
//! opened) and lends the view a [`TranscriptHost`]: how to read it, how to
//! write the reader's position, and where intents go. A press never changes
//! the session here; it hands the host a [`TranscriptIntent`].

mod actions;
mod approval;
mod approval_facts;
mod approval_model;
mod approval_record;
mod bindings;
mod body;
mod clock;
mod error_strings;
#[cfg(test)]
mod error_strings_tests;
mod held;
#[cfg(test)]
mod locale_tests;
mod message;
mod meta;
mod row;
mod rows;
mod state;
mod states;
mod stream_line;
mod strings;
mod tool;
mod tool_label;
mod tool_outcome;
mod viewport;

pub use approval::approval_facts_body;
pub use approval_model::{
    ApprovalDecision, ApprovalFacts, ApprovalOutcome, ApprovalPhase, ApprovalRecord,
    PendingApproval,
};
pub use bindings::{
    Binding, IntoMake, Make, Reach, chord, palette, transcript_bindings, transcript_bindings_in,
};
pub use error_strings::{
    ErrorReading, GovernanceCause, governance_cause, not_sent, reading as error_reading,
};
pub use row::{Reading, reading, set_reading};
pub use rows::{ReplyFigures, Row, RowKind, Source, ToolRow, TranscriptRows, rows_from};
pub use state::{Load, ShapeKind, ShapeRow, TranscriptState};
pub use strings::{explain, tokens as tokens_words};
pub use viewport::{TRANSCRIPT_KEY, transcript};

/// A row of the transcript by its key, or a held call by its id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct RowRef(pub String);

impl RowRef {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for RowRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a press in the transcript asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranscriptIntent {
    ToggleRow(RowRef),
    // Why: the waiting line on a held call was pressed, by the call's id;
    // the host brings that request forward in the composer's place and
    // focuses it.
    FocusHeld(RowRef),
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
#[derive(Debug)]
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
