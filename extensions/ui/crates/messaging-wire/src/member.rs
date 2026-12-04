//! Who is in a conversation, and how a request names someone to add.
//!
//! A member is a person or an agent. Its id is the user id of a person and
//! the name of an agent. A member list from a server that predates agents
//! names bare user ids, and still parses as people.

use serde::{Deserialize, Deserializer, Serialize};
use systemprompt_identifiers::UserId;

use crate::ids::MemberId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum MemberKind {
    #[default]
    User,
    Agent,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Member {
    pub id: MemberId,
    pub kind: MemberKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_read_seq: Option<i64>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum MemberShape {
    Bare(MemberId),
    Full {
        id: MemberId,
        #[serde(default)]
        kind: MemberKind,
        #[serde(default)]
        last_read_seq: Option<i64>,
    },
}

impl<'de> Deserialize<'de> for Member {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match MemberShape::deserialize(deserializer)? {
            MemberShape::Bare(id) => Self {
                id,
                kind: MemberKind::User,
                last_read_seq: None,
            },
            MemberShape::Full {
                id,
                kind,
                last_read_seq,
            } => Self {
                id,
                kind,
                last_read_seq,
            },
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum MemberRef {
    User(UserId),
    Agent(String),
}

#[derive(Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
enum TaggedRef {
    User(UserId),
    Agent(String),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RefShape {
    Bare(UserId),
    Tagged(TaggedRef),
}

impl<'de> Deserialize<'de> for MemberRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match RefShape::deserialize(deserializer)? {
            RefShape::Bare(user) | RefShape::Tagged(TaggedRef::User(user)) => Self::User(user),
            RefShape::Tagged(TaggedRef::Agent(name)) => Self::Agent(name),
        })
    }
}
