//! Request and response shapes of the messaging API.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt::identifiers::{DocumentId, UserId};

use crate::authorship::{AuthorKind, ConversationMode};
use crate::ids::{ChatMessageId, ConversationId};

pub(crate) const DM: &str = "dm";
pub(crate) const CHANNEL: &str = "channel";
pub const MAX_BODY_CHARS: usize = 8000;
pub(crate) const MAX_PAGE: i64 = 200;
pub(crate) const DEFAULT_PAGE: i64 = 50;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub(crate) struct ConversationView {
    pub(crate) id: ConversationId,
    pub(crate) kind: String,
    pub(crate) name: Option<String>,
    pub(crate) members: Vec<UserId>,
    pub(crate) last_seq: i64,
    pub(crate) last_read_seq: i64,
    pub(crate) unread: i64,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) mode: ConversationMode,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub(crate) struct MessageView {
    pub(crate) id: ChatMessageId,
    pub(crate) conversation_id: ConversationId,
    pub(crate) seq: i64,
    pub(crate) author_id: UserId,
    pub(crate) author_kind: AuthorKind,
    pub(crate) agent_label: Option<String>,
    pub(crate) body: String,
    pub(crate) attachments: Vec<DocumentId>,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) edited_at: Option<DateTime<Utc>>,
    pub(crate) deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub(crate) struct Person {
    pub(crate) id: UserId,
    pub(crate) username: String,
    pub(crate) display_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub(crate) struct LastMessage {
    pub(crate) seq: i64,
    pub(crate) author_id: UserId,
    pub(crate) author_kind: AuthorKind,
    pub(crate) agent_label: Option<String>,
    pub(crate) excerpt: String,
    pub(crate) deleted: bool,
    pub(crate) created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub(crate) struct ConversationSummary {
    pub(crate) conversation: ConversationView,
    pub(crate) people: Vec<Person>,
    pub(crate) last_message: Option<LastMessage>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum CreateConversation {
    Dm { with: UserId },
    Channel {
        name: String,
        #[serde(default)]
        members: Vec<UserId>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AddMember {
    pub(crate) user_id: UserId,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PostMessage {
    pub(crate) body: String,
    #[serde(default)]
    pub(crate) attachments: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EditMessage {
    pub(crate) body: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MarkRead {
    pub(crate) seq: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HistoryQuery {
    pub(crate) before_seq: Option<i64>,
    pub(crate) after_seq: Option<i64>,
    pub(crate) limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ConversationList {
    pub(crate) conversations: Vec<ConversationView>,
}

#[derive(Debug, Serialize)]
pub(crate) struct MessagePage {
    pub(crate) messages: Vec<MessageView>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ReadState {
    pub(crate) last_read_seq: i64,
}

#[derive(Debug, Serialize)]
pub(crate) struct UnreadEntry {
    pub(crate) conversation_id: ConversationId,
    pub(crate) unread: i64,
}

#[derive(Debug, Serialize)]
pub(crate) struct UnreadCounts {
    pub(crate) total: i64,
    pub(crate) conversations: Vec<UnreadEntry>,
}

pub fn checked_body(body: &str) -> Result<String, crate::MessagingError> {
    let trimmed = body.trim();
    let chars = trimmed.chars().count();
    if chars == 0 {
        return Err(crate::MessagingError::Invalid("a message needs a body"));
    }
    if chars > MAX_BODY_CHARS {
        return Err(crate::MessagingError::Invalid(
            "a message body is at most 8000 characters",
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn checked_channel_name(name: &str) -> Result<String, crate::MessagingError> {
    let name = name.trim().trim_start_matches('#').to_ascii_lowercase();
    let valid = (1..=40).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    if valid {
        Ok(name)
    } else {
        Err(crate::MessagingError::Invalid(
            "a channel name is 1 to 40 lowercase letters, digits, '-' or '_'",
        ))
    }
}

pub fn mentioned_names(body: &str) -> Vec<String> {
    let mut names: Vec<String> = body
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '!' | '?' | '(' | ')'))
        .filter_map(|token| token.strip_prefix('@'))
        .map(|name| name.trim_end_matches('.').to_lowercase())
        .filter(|name| !name.is_empty())
        .collect();
    names.sort();
    names.dedup();
    names
}
