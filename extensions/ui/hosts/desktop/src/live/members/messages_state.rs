//! What the Messages destination holds between frames.
//!
//! The open thread with its earlier pages and problem, the new-group form, the
//! browse list, and the conversations, directory, drafts and reads of the
//! signed-in account.

use systemprompt_identifiers::DocumentId;
use systemprompt_messaging_wire::{
    ChannelSummary, ConversationId, ConversationView, Directory, MemberRef, MessageView,
};
use systemprompt_ui_views::business::{GroupProblem, ThreadProblem};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::governance::PageLoad;

use super::error::MembersError;

#[derive(Debug, Clone)]
pub struct OpenThread {
    pub id: ConversationId,
    pub load: PageLoad,
    pub messages: Vec<MessageView>,
    pub sending: bool,
    pub failed: Option<MembersError>,
    pub view: Option<ConversationView>,
    pub problem: Option<ThreadProblem>,
    pub earlier: bool,
    pub exhausted: bool,
}

impl OpenThread {
    #[must_use]
    pub const fn new(id: ConversationId) -> Self {
        Self {
            id,
            load: PageLoad::Loading,
            messages: Vec::new(),
            sending: false,
            failed: None,
            view: None,
            problem: None,
            earlier: false,
            exhausted: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ComposeState {
    pub public: bool,
    pub agent_only: bool,
    pub invitees: Vec<MemberRef>,
    pub busy: bool,
    pub problem: Option<GroupProblem>,
    pub failed: Option<MembersError>,
}

#[derive(Debug, Clone, Default)]
pub struct BrowseState {
    pub load: PageLoad,
    pub channels: Vec<ChannelSummary>,
}

#[derive(Debug, Default)]
pub struct MessagesState {
    pub owner: Option<String>,
    pub people_load: PageLoad,
    pub leave_confirm: bool,
    pub load: PageLoad,
    pub conversations: Vec<ConversationView>,
    pub unread: u64,
    pub open: Option<OpenThread>,
    pub directory: Option<Directory>,
    pub directory_error: Option<MembersError>,
    pub browse: Option<BrowseState>,
    pub compose: Option<ComposeState>,
    pub starting: Option<MemberRef>,
    pub draft: TextEdit,
    pub group_name: TextEdit,
    pub opening: TextEdit,
    pub search: TextEdit,
    pub attachments: Vec<(DocumentId, String)>,
}
