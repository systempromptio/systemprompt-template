//! The JSON shapes the cloud chats routes speak.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// JSON: a message is an OpenCode document the instance stores and serves
// without interpreting it; this client reads its id and role and keeps the
// rest.
use serde_json::{Map, Value};

use super::ids::{ChatMessageId, ChatProviderId, ChatThreadId};

/// A model as `OpenCode` names it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChatModelRef {
    #[serde(rename = "providerID")]
    pub provider_id: ChatProviderId,
    pub id: String,
}

/// A thread's times in epoch milliseconds, as `OpenCode`'s session info.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatThreadTimes {
    pub created: i64,
    pub updated: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived: Option<i64>,
}

/// A thread as the instance answers it; a tombstone has `deleted: true`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatThread {
    pub id: ChatThreadId,
    pub title: String,
    pub model: Option<ChatModelRef>,
    pub revision: i64,
    pub time: ChatThreadTimes,
    pub deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// One page of the changes feed; `more` says another page is ready now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatChangesPage {
    pub threads: Vec<ChatThread>,
    pub cursor: String,
    pub more: bool,
}

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChatRole {
    User,
    Assistant,
}

/// One stored message: its id and role, and the rest of its document as it
/// came.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CloudChatMessage {
    pub id: ChatMessageId,
    #[serde(rename = "type")]
    pub role: ChatRole,
    // JSON: the `OpenCode` message document, kept lossless.
    #[serde(flatten)]
    pub document: Map<String, Value>,
}

/// One page of history, newest first; `before` is the id to ask with for older
/// ones.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMessagesPage {
    pub messages: Vec<CloudChatMessage>,
    pub more: bool,
    pub before: Option<ChatMessageId>,
}

/// A change to a thread; fields left out stay. An empty patch changes nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ChatModelRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

/// One part of a prompt: text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatPromptPart {
    #[serde(rename = "type")]
    pub kind: ChatPromptPartKind,
    pub text: String,
}

/// The kinds of part a prompt takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChatPromptPartKind {
    Text,
}

/// A message the person sends; the client mints its id, so a retry is
/// idempotent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatPromptRequest {
    #[serde(rename = "messageID")]
    pub message_id: ChatMessageId,
    pub parts: Vec<ChatPromptPart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ChatModelRef>,
}

impl ChatPromptRequest {
    pub fn text(message_id: ChatMessageId, text: impl Into<String>) -> Self {
        Self {
            message_id,
            parts: vec![ChatPromptPart {
                kind: ChatPromptPartKind::Text,
                text: text.into(),
            }],
            model: None,
        }
    }
}

/// What a prompt answers: the id of the reply it started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatPromptAccepted {
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: ChatMessageId,
}

/// A provider as the models list names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatProvider {
    pub id: ChatProviderId,
    pub name: String,
}

/// A model's context and output limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatModelLimit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<u32>,
}

/// A model a chat can use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatModelInfo {
    pub id: String,
    pub name: String,
    #[serde(rename = "providerID")]
    pub provider_id: ChatProviderId,
    pub provider: ChatProvider,
    pub reasoning: bool,
    pub tools: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<ChatModelLimit>,
}

/// The models a chat can use, in the order they are shown, with the instance's
/// suggestion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatModels {
    pub models: Vec<ChatModelInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

/// The error body: `{error: {key, message}, current?}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatFault {
    pub error: ChatFaultDetail,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<ChatThread>,
}

/// The stable key and message of an error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatFaultDetail {
    pub key: String,
    pub message: String,
}
