//! Chat: from the client's snapshots to what the Conversation section
//! hears of its list: the sessions (past conversations and runs together,
//! newest first), a change's outcome, and the agents.

use chrono::{DateTime, Utc};
use systemprompt_identifiers::ContextId;
use systemprompt_mobile::{
    AgentDirectorySnapshot, AgentProfile, ChatHistorySnapshot, ConversationChange,
    ConversationStatus,
};
use systemprompt_ui_screens::sidebar::{DayBucket, bucket};
use systemprompt_ui_sections::conversation::model::{
    AgentChoice, Day, SessionKind, SessionRow, SessionStanding,
};
use systemprompt_ui_sections::conversation::sessions::SessionsHeard;
use systemprompt_ui_sections::conversation::{
    self, ConversationAnswer, ConversationAsked, ConversationProblem,
};
use systemprompt_ui_sections::row::RowRef;

use super::words::{fault_words, phase};
use crate::clock::elapsed;
use crate::model::{ListPhase, RunRow, Tone};
use crate::state::PhoneState;

// Why: how many of an agent's examples an empty conversation offers.
const SUGGESTIONS: usize = 3;

const fn status(status: &ConversationStatus) -> SessionStanding {
    match status {
        ConversationStatus::Running => SessionStanding::Running,
        ConversationStatus::AwaitingApproval => SessionStanding::Waiting,
        ConversationStatus::Completed => SessionStanding::Done,
        ConversationStatus::Failed => SessionStanding::Failed,
        ConversationStatus::Idle | ConversationStatus::Offline | ConversationStatus::Cancelled => {
            SessionStanding::Idle
        },
    }
}

const fn tone(tone: Tone) -> SessionStanding {
    match tone {
        Tone::Active => SessionStanding::Running,
        Tone::Waiting => SessionStanding::Waiting,
        Tone::Bad => SessionStanding::Failed,
        Tone::Good => SessionStanding::Done,
        Tone::Neutral => SessionStanding::Idle,
    }
}

// Why: core's sidebar buckets (`systemprompt_ui_screens::sidebar`) folded to
// the three a phone's drawer has room for.
fn day(now: DateTime<Utc>, at: DateTime<Utc>) -> Day {
    match bucket(now.date_naive(), at.date_naive()) {
        DayBucket::Today => Day::Today,
        DayBucket::Yesterday => Day::Yesterday,
        DayBucket::PreviousWeek | DayBucket::PreviousMonth | DayBucket::Older => Day::Earlier,
    }
}

pub(super) fn row_ref(id: &ContextId) -> RowRef {
    RowRef(id.to_string())
}

// Why: runs and past conversations, newest first. Every phone chat is a
// `Remote` session, so it is listed by both; it is shown once, as the
// conversation, which opens its transcript.
#[must_use]
pub fn sessions(
    history: Option<&ChatHistorySnapshot>,
    runs: &[RunRow],
    now: DateTime<Utc>,
) -> Vec<SessionRow> {
    let chats = history.map_or(&[][..], |h| h.conversations.as_slice());
    let listed = |id: &ContextId| chats.iter().any(|chat| chat.context_id == *id);
    let row = |id: &ContextId, kind, standing, at: DateTime<Utc>| SessionRow {
        id: row_ref(id),
        title: String::new(),
        agent: String::new(),
        kind,
        standing,
        day: day(now, at),
        updated: elapsed(now, at),
    };
    let mut all: Vec<(DateTime<Utc>, SessionRow)> = runs
        .iter()
        .filter(|run| !listed(&run.id))
        .map(|run| {
            let base = row(&run.id, SessionKind::Run, tone(run.tone), run.updated_at);
            let found = SessionRow {
                title: run.title.clone(),
                agent: run.agent.clone(),
                ..base
            };
            (run.updated_at, found)
        })
        .chain(chats.iter().map(|chat| {
            let kind = SessionKind::Chat;
            let base = row(
                &chat.context_id,
                kind,
                status(&chat.status),
                chat.updated_at,
            );
            let found = SessionRow {
                title: chat.title.clone(),
                agent: chat.agent.to_string(),
                ..base
            };
            (chat.updated_at, found)
        }))
        .collect();
    all.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    all.into_iter().map(|(_, row)| row).collect()
}

fn choices(agents: &[AgentProfile]) -> Vec<AgentChoice> {
    agents
        .iter()
        .map(|agent| AgentChoice {
            name: agent.name.clone(),
            description: agent.description.clone(),
        })
        .collect()
}

// Why: what an empty conversation offers: the examples of the agent a send
// starts with.
fn suggestions(agents: &[AgentProfile]) -> Vec<String> {
    let first = agents.first().into_iter();
    first
        .flat_map(|agent| agent.skills.iter())
        .flat_map(|skill| skill.examples.iter())
        .filter(|example| !example.trim().is_empty())
        .take(SUGGESTIONS)
        .cloned()
        .collect()
}

// Why: a directory not read yet lists nothing, which is not "no agents":
// only a read that answered, or one that lists someone, replaces the list.
pub(super) fn agents(s: &mut PhoneState, agents: &[AgentProfile], answered: bool) {
    if answered || !agents.is_empty() {
        s.conversation.suggestions = suggestions(agents);
        s.set_agents(choices(agents));
    }
}

pub(super) fn directory(s: &mut PhoneState, snapshot: &AgentDirectorySnapshot) {
    agents(s, &snapshot.agents, snapshot.refreshed_at.is_some());
}

// Why: core's history names the last change it settled and the
// conversations a change is still in flight for; the section's own record
// of what it sent finds the ticket that outcome answers.
fn settled(s: &PhoneState, snapshot: &ChatHistorySnapshot) -> Option<ConversationAnswer> {
    let (conversation, refusal) = match snapshot.last_change.as_ref()? {
        ConversationChange::Renamed { conversation }
        | ConversationChange::Archived { conversation }
        | ConversationChange::Restored { conversation }
        | ConversationChange::Deleted { conversation } => (conversation, None),
        ConversationChange::Refused {
            conversation,
            fault,
        } => (conversation, Some(fault)),
    };
    if snapshot.changing.contains(conversation) {
        return None;
    }
    let row = row_ref(conversation);
    let sent = s.conversation.sessions.changing.iter();
    let ticket = sent.rev().find(|change| change.row == row)?.ticket;
    Some(
        refusal.map_or(ConversationAnswer::Changed(ticket), |fault| {
            ConversationAnswer::Refused {
                asked: ConversationAsked::Change(ticket),
                problem: ConversationProblem::Said(fault_words(s.locale, fault)),
            }
        }),
    )
}

pub(super) fn history(s: &mut PhoneState, snapshot: ChatHistorySnapshot) {
    s.history_agent = snapshot.agent.as_ref().map(ToString::to_string);
    if let Some(answer) = settled(s, &snapshot) {
        conversation::answer(s, answer);
    }
    s.heard.history = Some(snapshot);
    hear(s);
}

// Why: the session list as the section hears it, read again from the last
// snapshots whenever one changes or the minute turns (a row's day and age
// are words of now). A read that failed with nothing listed is a refusal;
// one still loading with nothing listed says nothing yet.
pub(crate) fn hear(s: &mut PhoneState) {
    let history = s.heard.history.as_ref();
    let read = history.map_or(ListPhase::Loading, |h| phase(s.locale, &h.phase));
    let archived_view = history.is_some_and(|h| h.archived);
    let runs: &[RunRow] = if archived_view { &[] } else { &s.runs.rows };
    let rows = sessions(history, runs, s.now);
    let more = history.is_some_and(|h| h.has_more);
    let archived = history.is_some_and(|h| h.archived);
    let answer = match read {
        ListPhase::Error { cause, .. } if rows.is_empty() => ConversationAnswer::Refused {
            asked: ConversationAsked::Sessions,
            problem: ConversationProblem::Said(cause),
        },
        ListPhase::Loading if rows.is_empty() => return,
        _ => ConversationAnswer::Sessions(Box::new(SessionsHeard {
            rows,
            archived,
            more,
        })),
    };
    conversation::answer(s, answer);
    s.settle_conversation();
}
