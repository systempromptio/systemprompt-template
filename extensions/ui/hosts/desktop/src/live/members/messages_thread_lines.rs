//! The open thread's lines from the server's messages.
//!
//! Who wrote each, how it reads (system note, card, agent turn), the day each
//! opens under and which follow their author closely, and how a failed call is
//! classed.

use chrono::{DateTime, Local, NaiveDate, Utc};
use systemprompt_messaging_wire::{
    AuthorKind, CardKind, ConversationClass, ConversationView, MessageView, system,
};
use systemprompt_ui_views::business::{
    AuthorKind as LineAuthor, CardKind as LineCard, CardView, MessageLine, MessageProblem,
    SystemCode, day_in,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::transcript::RowRef;

use super::error::MembersError;
use super::messages::OpenThread;
use super::messages_names::Names;

const GROUP_MINUTES: i64 = 5;

#[must_use]
pub fn problem(cause: &MembersError) -> MessageProblem {
    match cause {
        MembersError::NotAMember => MessageProblem::NotAMember,
        MembersError::Forbidden | MembersError::HumanRequired => MessageProblem::Forbidden,
        MembersError::NotServed => MessageProblem::NotServed,
        MembersError::NoInstance | MembersError::Unreachable(_) => MessageProblem::Unreachable,
        MembersError::NoIdentity => MessageProblem::NoAccount,
        MembersError::Answered { key, .. } => match key.as_str() {
            "not_a_member" => MessageProblem::NotAMember,
            "not_a_channel" => MessageProblem::NotAChannel,
            "channel_exists" => MessageProblem::ChannelExists,
            "unknown_member" => MessageProblem::UnknownMember,
            "unknown_agent" => MessageProblem::UnknownAgent,
            "invalid" | "invalid_params" | "invalid_id" => MessageProblem::Invalid,
            "conversation_not_found" | "message_not_found" => MessageProblem::NotFound,
            "not_author" => MessageProblem::NotAuthor,
            "not_creator" => MessageProblem::NotCreator,
            "document_share_refused" | "document_share_failed" | "step_up_required" => {
                MessageProblem::ShareRefused
            },
            _ => MessageProblem::Generic,
        },
        MembersError::StaleBase | MembersError::Refused(_) | MembersError::Protocol(_) => {
            MessageProblem::Generic
        },
    }
}

pub(super) fn when(locale: Locale, at: DateTime<Utc>) -> String {
    let local = at.with_timezone(&Local);
    match locale {
        Locale::En => local.format("%-I:%M %p").to_string(),
        Locale::Es | Locale::Fr | Locale::Nl => local.format("%H:%M").to_string(),
    }
}

fn day_of(at: DateTime<Utc>) -> NaiveDate {
    at.with_timezone(&Local).date_naive()
}

pub(super) fn day_label(locale: Locale, at: DateTime<Utc>) -> String {
    let day = day_of(at);
    let ago = Local::now()
        .date_naive()
        .signed_duration_since(day)
        .num_days();
    day_in(locale, ago, &day.format("%Y-%m-%d").to_string())
}

fn follows(prev: &MessageView, m: &MessageView) -> bool {
    prev.author_kind != AuthorKind::System
        && m.author_kind != AuthorKind::System
        && prev.author_kind == m.author_kind
        && prev.author_id == m.author_id
        && day_of(prev.created_at) == day_of(m.created_at)
        && m.created_at
            .signed_duration_since(prev.created_at)
            .num_minutes()
            < GROUP_MINUTES
}

pub(super) fn lines(
    names: Names<'_>,
    locale: Locale,
    messages: &[MessageView],
    knows: &dyn Fn(&str) -> bool,
) -> Vec<MessageLine> {
    let mut out = Vec::with_capacity(messages.len());
    let mut prev: Option<&MessageView> = None;
    for m in messages {
        let new_day = prev.is_none_or(|p| day_of(p.created_at) != day_of(m.created_at));
        let mut shown = line(names, locale, m, knows);
        shown.day = new_day.then(|| day_label(locale, m.created_at));
        shown.grouped = !new_day && prev.is_some_and(|p| follows(p, m));
        out.push(shown);
        prev = Some(m);
    }
    out
}

pub(super) fn system_code(m: &MessageView) -> Option<SystemCode> {
    if m.author_kind != AuthorKind::System {
        return None;
    }
    match m.body.as_str() {
        system::AGENT_UNAVAILABLE => Some(SystemCode::AgentUnavailable),
        system::TURN_BUDGET_SPENT => Some(SystemCode::TurnBudgetSpent),
        _ => None,
    }
}

pub(super) fn mine(names: Names<'_>, m: &MessageView) -> bool {
    m.author_kind == AuthorKind::User && names.me() == Some(m.author_id.as_str())
}

pub(super) fn mark_read(
    names: Names<'_>,
    c: &ConversationView,
    t: &OpenThread,
    lines: &mut [MessageLine],
) {
    if c.class != ConversationClass::Direct || c.members.len() != 2 {
        return;
    }
    let Some(me) = names.me() else {
        return;
    };
    let Some(seen) = c
        .members
        .iter()
        .find(|m| m.id.as_str() != me)
        .and_then(|m| m.last_read_seq)
    else {
        return;
    };
    let Some(last) = t
        .messages
        .iter()
        .filter(|m| m.seq <= seen && m.deleted_at.is_none() && mine(names, m))
        .max_by_key(|m| m.seq)
    else {
        return;
    };
    let id = last.id.to_string();
    if let Some(line) = lines.iter_mut().find(|line| line.id.0 == id) {
        line.read = true;
    }
}

pub(super) fn line(
    names: Names<'_>,
    locale: Locale,
    m: &MessageView,
    knows: &dyn Fn(&str) -> bool,
) -> MessageLine {
    MessageLine {
        id: RowRef(m.id.to_string()),
        author: match m.author_kind {
            AuthorKind::Agent => names.agent(m.author_id.as_str()),
            AuthorKind::User | AuthorKind::System => names.person(m.author_id.as_str()),
        },
        author_kind: match m.author_kind {
            AuthorKind::User => LineAuthor::Person,
            AuthorKind::Agent => LineAuthor::Agent,
            AuthorKind::System => LineAuthor::System,
        },
        mine: mine(names, m),
        body: m.body.clone(),
        when: when(locale, m.created_at),
        edited: m.edited_at.is_some(),
        deleted: m.deleted_at.is_some(),
        attachments: m.attachments.iter().map(ToString::to_string).collect(),
        card: m.card.as_ref().map(|card| CardView {
            id: RowRef(card.id.clone()),
            kind: match card.kind {
                CardKind::Session => LineCard::Session,
                CardKind::Document => LineCard::Document,
                CardKind::Approval => LineCard::Approval,
            },
            title: card.title.clone(),
            openable: card.kind != CardKind::Session || knows(&card.id),
        }),
        system: system_code(m),
        day: None,
        grouped: false,
        read: false,
    }
}
