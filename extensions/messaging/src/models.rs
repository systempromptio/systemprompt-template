//! Request and response shapes of the messaging API.
//!
//! The wire types live in `systemprompt-messaging-wire`, shared with the
//! desktop client, and are re-exported here; this module keeps the MCP-only
//! summaries and the body and name checks.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub(crate) use crate::rules::checked_body;
pub(crate) use systemprompt_messaging_wire::{
    AddMember, ChannelList, ChannelSummary, ConversationList, ConversationView, CreateConversation,
    Directory, EditMessage, HistoryQuery, MarkRead, MemberId, MessagePage, MessageView, Person,
    PostMessage, ReadState, RefillTurns, UnreadCounts, UnreadEntry,
};

pub(crate) const DM: &str = "dm";
pub(crate) const CHANNEL: &str = "channel";
pub(crate) const MAX_PAGE: i64 = 200;
pub(crate) const DEFAULT_PAGE: i64 = 50;

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct DirectoryQuery {
    #[serde(default)]
    pub(crate) query: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub(crate) struct LastMessage {
    pub(crate) seq: i64,
    pub(crate) author_id: MemberId,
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

pub(crate) fn checked_channel_name(name: &str) -> Result<String, crate::MessagingError> {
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

pub(crate) fn mentioned_names(body: &str) -> Vec<String> {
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
