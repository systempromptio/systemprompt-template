//! A message in a conversation, and a page of them.
//!
//! `author_id` is a member id: a user id when `author_kind` is `user`, the
//! agent's name when it is `agent`; a `system` message carries a code from
//! [`crate::system`] as its body. A card points at a session, document or
//! approval shared into the conversation.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use systemprompt_identifiers::DocumentId;

use crate::ids::{ChatMessageId, ConversationId, MemberId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum AuthorKind {
    #[default]
    User,
    Agent,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum CardKind {
    Session,
    Document,
    Approval,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Card {
    pub kind: CardKind,
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct MessageView {
    pub id: ChatMessageId,
    pub conversation_id: ConversationId,
    pub seq: i64,
    pub author_id: MemberId,
    #[serde(default)]
    pub author_kind: AuthorKind,
    pub body: String,
    #[serde(default)]
    pub attachments: Vec<DocumentId>,
    #[serde(default)]
    pub card: Option<Card>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub edited_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
// Why: lint-ok: core-duplicate a page of messaging DMs, not engine session messages
pub struct MessagePage {
    pub messages: Vec<MessageView>,
}
