//! The Messages destination as the host fills it for the view.

use systemprompt_ui_components::locale::Locale;

use crate::frame::work::Place;
use crate::governance::PageLoad;
use crate::transcript::RowRef;

/// Who is talking in a conversation, as the instance classes it: people
/// only, an agent writing for a person beside people, or agents only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConversationMode {
    #[default]
    H2h,
    A2h,
    A2a,
}

/// Who wrote a message: a person in their own words, or an agent for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AuthorKind {
    #[default]
    Person,
    Agent,
}

/// One conversation in the list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConversationRow {
    pub id: RowRef,
    pub title: String,
    pub unread: u32,
    pub selected: bool,
    pub mode: ConversationMode,
}

/// One message in a thread. `author` is the person the message belongs to;
/// `agent` names the agent that wrote it for them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MessageLine {
    pub id: RowRef,
    pub author: String,
    pub author_kind: AuthorKind,
    pub agent: Option<String>,
    pub mine: bool,
    pub body: String,
    pub when: String,
    pub edited: bool,
    pub deleted: bool,
    pub attachments: Vec<String>,
}

/// A document waiting to go with the next message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentChip {
    pub id: RowRef,
    pub name: String,
}

/// The open conversation. `earlier_shown` is whether an agents-only thread
/// draws all its lines rather than the last few.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ThreadView {
    pub title: String,
    pub mode: ConversationMode,
    pub earlier_shown: bool,
    pub load: PageLoad,
    pub messages: Vec<MessageLine>,
    pub attachments: Vec<AttachmentChip>,
    pub sending: bool,
    pub can_attach: bool,
    pub failed: Option<String>,
}

/// The Messages destination as drawn.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MessagesModel {
    pub locale: Locale,
    pub place: Place,
    pub load: PageLoad,
    pub unread: u32,
    pub conversations: Vec<ConversationRow>,
    pub thread: Option<ThreadView>,
}
