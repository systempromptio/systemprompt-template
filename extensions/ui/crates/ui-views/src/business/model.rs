//! The Messages destination as the host fills it for the view.

use systemprompt_ui_components::locale::Locale;

use crate::frame::work::Place;
use crate::governance::PageLoad;
use crate::transcript::RowRef;

/// One conversation in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationRow {
    pub id: RowRef,
    pub title: String,
    pub unread: u32,
    pub selected: bool,
}

/// One message in a thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageLine {
    pub id: RowRef,
    pub author: String,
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

/// The open conversation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ThreadView {
    pub title: String,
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
