//! The Messages destination a team works in beside the conversation: the
//! conversations of the install's messaging member and the open thread.
//!
//! It is drawn in the working pane from a plain model the host fills; a
//! press never changes state here, it hands the host an intent through the
//! dispatch function in its host struct, and the composer borrows the host's
//! own `TextEdit` through a lens.

mod bindings;
mod common;
mod messages;
mod model;
mod strings;

pub use bindings::messages_bindings_in;
pub use messages::messages_page;
pub use model::{
    AttachmentChip, ConversationRow, MessageLine, MessagesModel, ThreadView,
};

use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// What a press in the Messages destination asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessagesIntent {
    Refresh,
    Open(RowRef),
    CloseThread,
    Send,
    AttachOpenDocument,
    RemoveAttachment(RowRef),
    Retry,
}

impl MessagesIntent {
    #[must_use]
    pub const fn open(row: RowRef) -> Self {
        Self::Open(row)
    }

    #[must_use]
    pub const fn remove_attachment(row: RowRef) -> Self {
        Self::RemoveAttachment(row)
    }
}

/// Where a field's text lives in the host's state.
pub type Lens<S> = fn(&mut S) -> &mut TextEdit;

/// The Messages destination's dispatch and its composer.
#[derive(Debug)]
pub struct MessagesHost<S> {
    pub send: fn(&mut S, MessagesIntent),
    pub draft: Lens<S>,
}

impl<S> Clone for MessagesHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for MessagesHost<S> {}
