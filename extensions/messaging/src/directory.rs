//! The members directory: who a signed-in member may see and message.
//!
//! Every active account is listed except service accounts, bots and scanners,
//! which are never shown and can never be messaged. The default is that every
//! member sees every other member; [`can_see`] is the one place that decision
//! is made, so a later rule (by group or organisation) is a change to it alone.
//! The directory never carries an email address.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt::identifiers::UserId;
use systemprompt::users::{User, UserRole};

use crate::MessagingError;
use crate::ids::ConversationId;

pub(crate) const DEFAULT_PEOPLE_PAGE: i64 = 50;
pub(crate) const MAX_PEOPLE_PAGE: i64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MemberKind {
    Person,
    Anonymous,
    Service,
}

#[must_use]
pub fn member_kind(user: &User) -> MemberKind {
    if user.is_service_account() || user.is_bot || user.is_scanner {
        MemberKind::Service
    } else if user.has_role(UserRole::Anonymous) {
        MemberKind::Anonymous
    } else {
        MemberKind::Person
    }
}

#[must_use]
pub fn messageable(user: &User) -> bool {
    user.is_active() && member_kind(user) != MemberKind::Service
}

#[must_use]
pub fn can_see(_viewer: &User, candidate: &User) -> bool {
    messageable(candidate)
}

#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PeopleQuery {
    #[schemars(description = "Words to match against a member's name or username; omit to list everyone")]
    #[serde(default)]
    pub(crate) query: Option<String>,
    #[schemars(description = "Members per page, 1 to 100; 50 when omitted")]
    #[serde(default)]
    pub(crate) limit: Option<i64>,
    #[schemars(description = "Pass next_cursor from the previous page for the next one")]
    #[serde(default)]
    pub(crate) cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub(crate) struct Member {
    pub(crate) id: UserId,
    pub(crate) username: String,
    pub(crate) display_name: Option<String>,
    pub(crate) kind: MemberKind,
    pub(crate) dm_conversation_id: Option<ConversationId>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub(crate) struct MemberPage {
    pub(crate) members: Vec<Member>,
    pub(crate) next_cursor: Option<String>,
}

pub fn parse_cursor(cursor: Option<&str>) -> Result<i64, MessagingError> {
    let Some(raw) = cursor.map(str::trim).filter(|raw| !raw.is_empty()) else {
        return Ok(0);
    };
    raw.parse::<i64>()
        .ok()
        .filter(|offset| *offset >= 0)
        .ok_or(MessagingError::Invalid(
            "cursor is not one this directory returned",
        ))
}
