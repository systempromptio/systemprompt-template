//! The messaging member's pure rules: conversation class and access, DM keys,
//! visibility, author and card kinds, bodies and turn budgets.

use systemprompt::identifiers::UserId;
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
pub fn conversation_class(kind: ConversationKind, members: &[MemberKind]) -> ConversationClass {
    let has_user = members.contains(&MemberKind::User);
    let has_agent = members.contains(&MemberKind::Agent);
    match kind {
        ConversationKind::Dm if has_agent => ConversationClass::Agent,
        ConversationKind::Dm => ConversationClass::Direct,
        ConversationKind::Channel if has_user => ConversationClass::Group,
        ConversationKind::Channel => ConversationClass::AgentOnly,
    }
}

#[must_use]
pub fn effective_visibility(class: ConversationClass, stored: Visibility) -> Visibility {
    if class == ConversationClass::AgentOnly {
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
    members: &[MemberKind],
) -> Option<Access> {
    if is_member {
        return Some(Access::Member);
    }
    if kind != ConversationKind::Channel {
        return None;
    }
    let agent_only = !members.contains(&MemberKind::User) && members.contains(&MemberKind::Agent);
    (stored == Visibility::Public || agent_only).then_some(Access::Reader)
}

#[must_use]
pub fn dm_key(a: &UserId, b: &UserId) -> String {
    let (low, high) = if a.as_str() <= b.as_str() { (a, b) } else { (b, a) };
    format!("{}|{}", low.as_str(), high.as_str())
}

#[must_use]
pub fn agent_dm_key(user: &UserId, agent: &str) -> String {
    format!("{}|agent:{agent}", user.as_str())
}

#[must_use]
pub fn is_agent_only(creator: &UserId, people: &[UserId], agents: &[String]) -> bool {
    !agents.is_empty() && people.iter().all(|person| person == creator)
}

#[must_use]
pub fn refilled_turns(requested: Option<i32>) -> i32 {
    requested.unwrap_or(DEFAULT_TURN_BUDGET).clamp(1, MAX_TURN_BUDGET)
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
        return Err(MessagingError::Invalid("a card title is 1 to 200 characters"));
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
