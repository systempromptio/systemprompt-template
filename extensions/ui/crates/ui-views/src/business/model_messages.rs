//! The Messages view model: plain data the host fills from the messaging
//! member's answers and its directory, every row named by a [`RowRef`].
//!
//! The rail holds four conversation sections (groups, direct messages, agent
//! conversations with a person, agent-only conversations) and the people and
//! agents directory; beside it the open thread, the browse list of public
//! groups or the new-group form.

use systemprompt_ui_components::locale::Locale;

use crate::frame::work::Place;
use crate::governance::PageLoad;
use crate::transcript::RowRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConversationClass {
    #[default]
    Group,
    Direct,
    Agent,
    AgentOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThreadAccess {
    #[default]
    Member,
    Reader,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PartyKind {
    #[default]
    Person,
    Agent,
    Group,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AuthorKind {
    #[default]
    Person,
    Agent,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardKind {
    Session,
    Document,
    Approval,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadProblem {
    NotFound,
    Forbidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageProblem {
    NotAMember,
    NotAChannel,
    ChannelExists,
    UnknownMember,
    UnknownAgent,
    Invalid,
    Forbidden,
    NotFound,
    NotAuthor,
    NotCreator,
    ShareRefused,
    NoAccount,
    Unreachable,
    NotServed,
    Generic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemCode {
    AgentUnavailable,
    TurnBudgetSpent,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConversationRow {
    pub id: RowRef,
    pub title: String,
    pub unread: u32,
    pub selected: bool,
    pub kind: PartyKind,
    pub avatar_id: String,
    pub public: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DirectoryRow {
    pub id: RowRef,
    pub name: String,
    pub handle: String,
    pub kind: PartyKind,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BrowseRow {
    pub id: RowRef,
    pub name: String,
    pub members: u32,
    pub joined: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BrowseView {
    pub load: PageLoad,
    pub groups: Vec<BrowseRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InviteeRow {
    pub id: RowRef,
    pub name: String,
    pub handle: String,
    pub kind: PartyKind,
    pub checked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupProblem {
    BadName,
    NeedsAgent,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NewGroupView {
    pub public: bool,
    pub agent_only: bool,
    pub invitees: Vec<InviteeRow>,
    pub busy: bool,
    pub problem: Option<GroupProblem>,
    pub failed: Option<MessageProblem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardView {
    pub id: RowRef,
    pub kind: CardKind,
    pub title: String,
    pub openable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MessageLine {
    pub id: RowRef,
    pub author: String,
    pub author_kind: AuthorKind,
    pub mine: bool,
    pub body: String,
    pub when: String,
    pub edited: bool,
    pub deleted: bool,
    pub attachments: Vec<String>,
    pub card: Option<CardView>,
    pub system: Option<SystemCode>,
    pub day: Option<String>,
    pub grouped: bool,
    pub read: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentChip {
    pub id: RowRef,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurnBudget {
    pub left: u32,
    pub spent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags the thread view reads one by one"
)]
pub struct ThreadView {
    pub id: RowRef,
    pub known: bool,
    pub problem: Option<ThreadProblem>,
    pub title: String,
    pub class: ConversationClass,
    pub access: ThreadAccess,
    pub public: bool,
    pub members: String,
    pub turns: Option<TurnBudget>,
    pub thinking: bool,
    pub load: PageLoad,
    pub messages: Vec<MessageLine>,
    pub attachments: Vec<AttachmentChip>,
    pub sending: bool,
    pub can_attach: bool,
    pub failed: Option<MessageProblem>,
    pub can_refill: bool,
    pub can_leave: bool,
    pub confirm_leave: bool,
    pub has_earlier: bool,
    pub loading_earlier: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MessagesModel {
    pub locale: Locale,
    pub place: Place,
    pub load: PageLoad,
    pub unread: u32,
    pub people_load: PageLoad,
    pub me: Option<DirectoryRow>,
    pub conversations: Vec<ConversationRow>,
    pub groups: Vec<ConversationRow>,
    pub direct: Vec<ConversationRow>,
    pub agents: Vec<ConversationRow>,
    pub agent_conversations: Vec<ConversationRow>,
    pub people: Vec<DirectoryRow>,
    pub browse: Option<BrowseView>,
    pub compose: Option<NewGroupView>,
    pub thread: Option<ThreadView>,
}
