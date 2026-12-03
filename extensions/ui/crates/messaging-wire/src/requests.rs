//! Request bodies and query strings of the messaging routes, and the small
//! answers that go with them.
//!
//! A DM or a new member is named by a [`MemberRef`]; a bare user id, as a
//! client that predates agents sends it, still names a person. A channel is
//! created private unless asked otherwise, may carry an opening message for
//! its agents, is agent-only only when `agent_only` asks for it (then it
//! names agents and no people), and an agent-only conversation's turns are
//! refilled with [`RefillTurns`].

use serde::{Deserialize, Deserializer, Serialize};
use systemprompt_identifiers::UserId;

use crate::conversation::Visibility;
use crate::ids::ConversationId;
use crate::member::MemberRef;
use crate::message::Card;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CreateConversation {
    Dm {
        with: MemberRef,
    },
    Channel {
        name: String,
        #[serde(default)]
        visibility: Visibility,
        #[serde(default)]
        members: Vec<MemberRef>,
        #[serde(default)]
        opening: Option<String>,
        #[serde(default)]
        agent_only: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AddMember {
    pub member: MemberRef,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum AddMemberShape {
    Member { member: MemberRef },
    Legacy { user_id: UserId },
}

impl<'de> Deserialize<'de> for AddMember {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match AddMemberShape::deserialize(deserializer)? {
            AddMemberShape::Member { member } => Self { member },
            AddMemberShape::Legacy { user_id } => Self {
                member: MemberRef::User(user_id),
            },
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostMessage {
    pub body: String,
    #[serde(default)]
    pub attachments: Vec<String>,
    #[serde(default)]
    pub card: Option<Card>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditMessage {
    pub body: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkRead {
    pub seq: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefillTurns {
    #[serde(default)]
    pub turns: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_seq: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_seq: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ReadState {
    pub last_read_seq: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct UnreadEntry {
    pub conversation_id: ConversationId,
    pub unread: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct UnreadCounts {
    pub total: i64,
    #[serde(default)]
    pub conversations: Vec<UnreadEntry>,
}
