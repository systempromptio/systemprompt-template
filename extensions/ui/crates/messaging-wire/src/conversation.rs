//! A conversation as the caller sees it, and the public groups they can
//! browse.
//!
//! `kind` is the stored shape (a direct message or a channel); `class` is
//! the server's reading of who is in it, which picks the rail section:
//! `group` (a channel), `direct` (two people), `agent` (a person and an
//! agent) and `agent_only` (a channel created agent-only, always public; it
//! stays agent-only when people join it). `access` says whether the caller
//! belongs (`member`) or only reads a public group or agent-only
//! conversation (`reader`); `can_refill` says whether the caller may refill
//! its agents' turns. Fields a server that predates them leaves out take
//! their defaults.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::ConversationId;
use crate::member::Member;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum ConversationKind {
    Dm,
    #[default]
    Channel,
}

impl ConversationKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dm => "dm",
            Self::Channel => "channel",
        }
    }

    #[must_use]
    pub fn from_stored(kind: &str) -> Self {
        if kind == Self::Dm.as_str() {
            Self::Dm
        } else {
            Self::Channel
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum ConversationClass {
    #[default]
    Group,
    Direct,
    Agent,
    AgentOnly,
}

impl ConversationClass {
    #[must_use]
    pub const fn of_kind(kind: ConversationKind) -> Self {
        match kind {
            ConversationKind::Dm => Self::Direct,
            ConversationKind::Channel => Self::Group,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    #[default]
    Private,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Access {
    #[default]
    Member,
    Reader,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ConversationView {
    pub id: ConversationId,
    pub kind: ConversationKind,
    #[serde(default)]
    pub class: ConversationClass,
    #[serde(default)]
    pub visibility: Visibility,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub members: Vec<Member>,
    pub last_seq: i64,
    #[serde(default)]
    pub last_read_seq: i64,
    #[serde(default)]
    pub unread: i64,
    #[serde(default)]
    pub turn_budget: Option<i32>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub access: Access,
    #[serde(default)]
    pub can_refill: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ConversationList {
    pub conversations: Vec<ConversationView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ChannelSummary {
    pub id: ConversationId,
    pub name: String,
    #[serde(default)]
    pub member_count: i64,
    #[serde(default)]
    pub joined: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ChannelList {
    pub channels: Vec<ChannelSummary>,
}
