//! The messaging member's answers and bodies (`/api/messaging`), from its
//! `models.rs`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use systemprompt_identifiers::DocumentId;

use super::ids::{ChatMessageId, ConversationId, MemberUserId};

/// Who is talking in a conversation, as the instance classes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    H2h,
    A2h,
    A2a,
}

/// Whether a person or an agent for them wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthorKind {
    #[default]
    Person,
    Agent,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ConversationView {
    pub id: ConversationId,
    pub kind: String,
    #[serde(default)]
    pub name: Option<String>,
    pub members: Vec<MemberUserId>,
    pub last_seq: i64,
    pub unread: i64,
    #[serde(default)]
    pub mode: Mode,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ConversationList {
    pub conversations: Vec<ConversationView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MessageView {
    pub id: ChatMessageId,
    pub seq: i64,
    pub author_id: MemberUserId,
    #[serde(default)]
    pub author_kind: AuthorKind,
    #[serde(default)]
    pub agent_label: Option<String>,
    pub body: String,
    #[serde(default)]
    pub attachments: Vec<DocumentId>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub edited_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MessagePage {
    pub messages: Vec<MessageView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct UnreadCounts {
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PostMessage {
    pub body: String,
    pub attachments: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MarkRead {
    pub seq: i64,
}
