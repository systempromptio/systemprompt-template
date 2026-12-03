//! The messaging member's pure rules: conversation class and access, DM keys,
//! visibility, author and card kinds, bodies and turn budgets.

use systemprompt::identifiers::UserId;
use systemprompt::models::auth::Permission;
use systemprompt_messaging_wire::system::{DEFAULT_TURN_BUDGET, MAX_TURN_BUDGET};
use systemprompt_messaging_wire::{
    Access, AuthorKind, Card, CardKind, ConversationClass, ConversationKind, MemberKind, Visibility,
};

use crate::MessagingError;

pub const MAX_BODY_CHARS: usize = 8000;
pub const MAX_CARD_ID_CHARS: usize = 200;
pub const MAX_CARD_TITLE_CHARS: usize = 200;
pub const SYSTEM_AUTHOR: &str = "system";

#[must_use]
pub fn conversation_class(
    kind: ConversationKind,
    agent_only: bool,
    members: &[MemberKind],
) -> ConversationClass {
    match kind {
        ConversationKind::Dm if members.contains(&MemberKind::Agent) => ConversationClass::Agent,
        ConversationKind::Dm => ConversationClass::Direct,
        ConversationKind::Channel if agent_only => ConversationClass::AgentOnly,
        ConversationKind::Channel => ConversationClass::Group,
    }
}

#[must_use]
pub const fn effective_visibility(agent_only: bool, stored: Visibility) -> Visibility {
    if agent_only {
        Visibility::Public
    } else {
        stored
    }
}

#[must_use]
pub fn access(
    is_member: bool,
    kind: ConversationKind,
    stored: Visibility,
    agent_only: bool,
) -> Option<Access> {
    if is_member {
        return Some(Access::Member);
    }
    if kind != ConversationKind::Channel {
        return None;
    }
    (stored == Visibility::Public || agent_only).then_some(Access::Reader)
}

#[must_use]
pub const fn may_steer(is_member: bool, is_creator: bool, is_turn_owner: bool) -> bool {
    is_member || is_creator || is_turn_owner
}

#[must_use]
pub const fn may_refill(is_member: bool, steers: bool, has_agent: bool) -> bool {
    has_agent && (is_member || steers)
}

#[must_use]
pub fn caller_permissions(roles: &[String]) -> Vec<Permission> {
    let mut held: Vec<Permission> = roles
        .iter()
        .filter_map(|role| role.parse::<Permission>().ok())
        .filter(Permission::is_user_role)
        .collect();
    if held.is_empty() {
        held.push(Permission::User);
    }
    held
}

#[must_use]
pub fn may_use_agent(held: &[Permission], oauth_required: bool, required: &[Permission]) -> bool {
    !oauth_required
        || required
            .iter()
            .any(|scope| held.iter().any(|permission| permission.grants(scope)))
}

#[must_use]
pub fn dm_key(a: &UserId, b: &UserId) -> String {
    let (low, high) = if a.as_str() <= b.as_str() {
        (a, b)
    } else {
        (b, a)
    };
    format!("{}|{}", low.as_str(), high.as_str())
}

#[must_use]
pub fn agent_dm_key(user: &UserId, agent: &str) -> String {
    format!("{}|agent:{agent}", user.as_str())
}

pub fn checked_agent_only(
    agent_only: bool,
    creator: &UserId,
    people: &[UserId],
    agents: &[String],
) -> Result<bool, MessagingError> {
    if !agent_only {
        return Ok(false);
    }
    if people.iter().any(|person| person != creator) {
        return Err(MessagingError::Invalid(
            "an agent-only conversation invites agents and no people",
        ));
    }
    if agents.is_empty() {
        return Err(MessagingError::Invalid(
            "an agent-only conversation needs an agent",
        ));
    }
    Ok(true)
}

#[must_use]
pub fn member_target(segment: &str) -> (MemberKind, String) {
    let segment = segment.trim();
    segment.strip_prefix("agent:").map_or_else(
        || (MemberKind::User, segment.to_owned()),
        |name| (MemberKind::Agent, name.trim().to_owned()),
    )
}

#[must_use]
pub const fn member_kind_str(kind: MemberKind) -> &'static str {
    match kind {
        MemberKind::User => "user",
        MemberKind::Agent => "agent",
    }
}

#[must_use]
pub fn agent_unavailable_already(newest_first: &[(AuthorKind, &str)], code: &str) -> bool {
    newest_first
        .iter()
        .find(|(kind, _)| *kind != AuthorKind::User)
        .is_some_and(|(kind, body)| *kind == AuthorKind::System && *body == code)
}

#[must_use]
pub fn refilled_turns(requested: Option<i32>) -> i32 {
    requested
        .unwrap_or(DEFAULT_TURN_BUDGET)
        .clamp(1, MAX_TURN_BUDGET)
}

pub fn checked_body(body: &str) -> Result<String, MessagingError> {
    let trimmed = body.trim();
    let chars = trimmed.chars().count();
    if chars == 0 {
        return Err(MessagingError::Invalid("a message needs a body"));
    }
    if chars > MAX_BODY_CHARS {
        return Err(MessagingError::Invalid(
            "a message body is at most 8000 characters",
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn checked_card(card: Option<&Card>) -> Result<Option<Card>, MessagingError> {
    let Some(card) = card else {
        return Ok(None);
    };
    let id = card.id.trim();
    let title = card.title.trim();
    if id.is_empty() || id.chars().count() > MAX_CARD_ID_CHARS {
        return Err(MessagingError::Invalid("a card id is 1 to 200 characters"));
    }
    if title.is_empty() || title.chars().count() > MAX_CARD_TITLE_CHARS {
        return Err(MessagingError::Invalid(
            "a card title is 1 to 200 characters",
        ));
    }
    Ok(Some(Card {
        kind: card.kind,
        id: id.to_owned(),
        title: title.to_owned(),
    }))
}

pub fn post_body(body: &str, card: Option<&Card>) -> Result<String, MessagingError> {
    match card {
        Some(card) if body.trim().is_empty() => checked_body(&card.title),
        _ => checked_body(body),
    }
}

#[must_use]
pub fn agent_matches(query: &str, name: &str, display_name: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || name.to_lowercase().contains(&query)
        || display_name.to_lowercase().contains(&query)
}

#[must_use]
pub const fn visibility_str(visibility: Visibility) -> &'static str {
    match visibility {
        Visibility::Public => "public",
        Visibility::Private => "private",
    }
}

#[must_use]
pub fn visibility_of(stored: &str) -> Visibility {
    if stored == "public" {
        Visibility::Public
    } else {
        Visibility::Private
    }
}

#[must_use]
pub fn member_kind_of(stored: &str) -> MemberKind {
    if stored == "agent" {
        MemberKind::Agent
    } else {
        MemberKind::User
    }
}

#[must_use]
pub const fn author_kind_str(kind: AuthorKind) -> &'static str {
    match kind {
        AuthorKind::User => "user",
        AuthorKind::Agent => "agent",
        AuthorKind::System => "system",
    }
}

#[must_use]
pub fn author_kind_of(stored: &str) -> AuthorKind {
    match stored {
        "agent" => AuthorKind::Agent,
        "system" => AuthorKind::System,
        _ => AuthorKind::User,
    }
}

#[must_use]
pub const fn card_kind_str(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Session => "session",
        CardKind::Document => "document",
        CardKind::Approval => "approval",
    }
}

#[must_use]
pub fn card_kind_of(stored: &str) -> Option<CardKind> {
    match stored {
        "session" => Some(CardKind::Session),
        "document" => Some(CardKind::Document),
        "approval" => Some(CardKind::Approval),
        _ => None,
    }
}

#[must_use]
pub fn card_of(kind: Option<&str>, id: Option<String>, title: Option<String>) -> Option<Card> {
    Some(Card {
        kind: card_kind_of(kind?)?,
        id: id?,
        title: title?,
    })
}
