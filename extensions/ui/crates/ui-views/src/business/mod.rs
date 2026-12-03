//! The business destinations a team works in beside the conversation: the
//! Messages destination (the conversations of the install's messaging member
//! and the open thread, drawn for the kind of sender) and the Members
//! destination (everyone the instance lists, with the way to message them).
//!
//! Each is drawn in the working pane from a plain model the host fills; a
//! press never changes state here, it hands the host an intent through the
//! dispatch function in its host struct, and a field borrows the host's own
//! `TextEdit` through a lens.

mod bindings;
mod common;
mod members;
mod members_bindings;
mod members_state;
mod messages;
mod messages_composer;
mod messages_kinds;
mod messages_thread;
mod model;
mod model_members;
mod strings;

pub use bindings::messages_bindings_in;
pub use members::{MembersEdits, members_page};
pub use members_bindings::members_bindings_in;
pub use messages::messages_page;
pub use model::{
    AttachmentChip, AuthorKind, ConversationMode, ConversationRow, MessageLine, MessagesModel,
    ThreadView,
};
pub use model_members::{
    GroupDraft, GroupProblem, MemberKind, MemberRow, MembersLoad, MembersModel,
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
    ToggleEarlier,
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

/// What a press in the Members destination asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MembersIntent {
    Refresh,
    Retry,
    Search,
    LoadMore,
    Message(RowRef),
    ToggleSelect(RowRef),
    ClearSelection,
    CreateGroup,
}

impl MembersIntent {
    #[must_use]
    pub const fn message(row: RowRef) -> Self {
        Self::Message(row)
    }

    #[must_use]
    pub const fn toggle_select(row: RowRef) -> Self {
        Self::ToggleSelect(row)
    }
}

/// The Members destination's dispatch and its two fields: the search and
/// the new group's name.
#[derive(Debug)]
pub struct MembersHost<S> {
    pub send: fn(&mut S, MembersIntent),
    pub search: Lens<S>,
    pub group_name: Lens<S>,
}

impl<S> Clone for MembersHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for MembersHost<S> {}
