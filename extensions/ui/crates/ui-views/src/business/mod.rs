//! The destinations a team works in beside the conversation.
//!
//! Messages (the team's conversations: groups, direct messages, agent threads,
//! and the open thread) and Members (the people and agents of the instance,
//! with the way to message them).
//!
//! Each is drawn in the working pane from a plain model the host fills; a
//! press never changes state here, it hands the host an intent through the
//! dispatch function in its host struct, and a text field borrows the
//! host's own `TextEdit` through a lens.

mod common;
#[cfg(test)]
mod locale_tests;
#[cfg(test)]
mod locale_tests_thread;
mod members;
mod members_bindings;
mod members_state;
mod messages;
mod messages_bindings;
mod messages_browse;
mod messages_composer;
mod messages_foot;
mod messages_lines;
mod messages_new;
mod messages_rail;
mod messages_thread;
mod model_members;
mod model_messages;
mod strings;

pub use members::{MembersEdits, members_page};
pub use members_bindings::members_bindings_in;
pub use messages::messages_page;
pub use messages_bindings::{
    day_in, message_problem_in, messages_bindings, messages_bindings_in, share_to_in,
};
pub use model_members::{GroupDraft, MembersLoad, MembersModel};
pub use model_messages::{
    AttachmentChip, AuthorKind, BrowseRow, BrowseView, CardKind, CardView, ConversationClass,
    ConversationRow, DirectoryRow, GroupProblem, InviteeRow, MessageLine, MessageProblem,
    MessagesModel, NewGroupView, PartyKind, SystemCode, ThreadAccess, ThreadProblem, ThreadView,
    TurnBudget,
};

use systemprompt_ui_components::reference::Reference;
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
    StartDm(RowRef),
    NewGroup,
    SetVisibility(bool),
    SetAgentOnly(bool),
    ToggleInvite(RowRef),
    CreateGroup,
    CancelNew,
    Browse,
    CloseBrowse,
    Join(RowRef),
    Leave,
    AddMember(RowRef),
    Continue,
    OpenCard(RowRef),
    OpenReference(Reference),
    CancelLeave,
    LoadEarlier,
}

/// What a press in the Members destination asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MembersIntent {
    Refresh,
    Retry,
    Message(RowRef),
    ToggleSelect(RowRef),
    ClearSelection,
    CreateGroup,
}

/// Where a field's text lives in the host's state.
pub type Lens<S> = fn(&mut S) -> &mut TextEdit;

macro_rules! copy_host {
    ($name:ident) => {
        impl<S> Clone for $name<S> {
            fn clone(&self) -> Self {
                *self
            }
        }

        impl<S> Copy for $name<S> {}
    };
}

/// The Messages destination's dispatch and its composer.
#[derive(Debug)]
pub struct MessagesHost<S> {
    pub send: fn(&mut S, MessagesIntent),
    pub draft: Lens<S>,
    pub name: Lens<S>,
    pub opening: Lens<S>,
    pub search: Lens<S>,
}
copy_host!(MessagesHost);

#[derive(Debug, Clone, Copy)]
pub struct MessagesEdits<'a> {
    pub draft: &'a TextEdit,
    pub name: &'a TextEdit,
    pub opening: &'a TextEdit,
    pub search: &'a TextEdit,
}

/// The Members destination's dispatch and its two fields: the search and the
/// new group's name.
#[derive(Debug)]
pub struct MembersHost<S> {
    pub send: fn(&mut S, MembersIntent),
    pub search: Lens<S>,
    pub group_name: Lens<S>,
}
copy_host!(MembersHost);
