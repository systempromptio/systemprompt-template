//! The messaging member's people directory (`GET /api/messaging/people`) and
//! the body that opens a direct message or starts a group, from its
//! `directory.rs` and `models.rs`.

use serde::{Deserialize, Serialize};

use super::ids::{ConversationId, MemberUserId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PersonKind {
    #[default]
    Person,
    Anonymous,
}

/// One member the caller may see and message.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Person {
    pub id: MemberUserId,
    pub username: String,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub kind: PersonKind,
    #[serde(default)]
    pub dm_conversation_id: Option<ConversationId>,
}

impl Person {
    #[must_use]
    pub fn name(&self) -> String {
        self.display_name
            .clone()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| self.username.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PersonPage {
    pub members: Vec<Person>,
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CreateConversation {
    Dm {
        with: MemberUserId,
    },
    Channel {
        name: String,
        members: Vec<MemberUserId>,
    },
}
