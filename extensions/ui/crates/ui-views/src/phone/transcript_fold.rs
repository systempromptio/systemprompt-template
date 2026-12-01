//! The one fold from what the phone's library reports of a session to what
//! the shared transcript draws: a conversation's ordered transcript (each
//! sent message, each streamed message and each tool call, in the order the
//! library lists them), and a run's served AG-UI events, both into core's
//! `MessageWithParts`. Nothing is dropped: text, reasoning (a custom
//! reasoning event), attachments, each tool call with its arguments, whether
//! it finished and what it returned, and a run's failure as the reply's
//! error. A call held for approval becomes a pending approval; the
//! transcript draws it as a waiting line on the tool it holds.
//!
//! The store's ids are minted shapes; here they are made from what they
//! stand for (the session, the source id and the position), so a row keeps
//! its key across every snapshot and the reader's opened rows stay open.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Utc};
use systemprompt_mobile::{
    AgUiEvent, ConversationSnapshot, CustomPayload, HeldCall, MessageRole, SessionEvent,
    TranscriptItem,
};
use systemprompt_screens::store::{MessageWithParts, SessionId};
use systemprompt_screens::tools::PermissionRequest;

use super::fold_draft::Draft;
use super::fold_store::build;
use crate::transcript::{ApprovalFacts, ApprovalPhase, PendingApproval};

const TIME_BITS: u32 = 12;
const SEQ_MASK: u64 = (1 << TIME_BITS) - 1;
const SUFFIX_MASK: u64 = (1 << 40) - 1;

#[must_use]
pub fn ms(at: SystemTime) -> i64 {
    at.duration_since(UNIX_EPOCH).map_or(0, |since| {
        i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
    })
}

// Why: a store id in its minted shape (prefix, 16 hex of time and order, 10
// hex of tail), made from what it stands for so it is the same every time.
pub(super) fn shaped(prefix: &str, at_ms: i64, seq: usize, source: &str) -> String {
    let order = u64::try_from(seq).unwrap_or(SEQ_MASK) & SEQ_MASK;
    let stamp = (u64::try_from(at_ms.max(0)).unwrap_or(0) << TIME_BITS) | order;
    let mut hasher = DefaultHasher::new();
    source.hash(&mut hasher);
    let tail = hasher.finish() & SUFFIX_MASK;
    format!("{prefix}_{stamp:016x}{tail:010x}")
}

/// The store's session id for a session the instance names `context`.
#[must_use]
pub fn session_id(context: &str) -> Option<SessionId> {
    SessionId::parse(&shaped(SessionId::PREFIX, 0, 0, context)).ok()
}

/// A conversation folded: its messages, and its held calls as approvals.
#[must_use]
pub fn conversation(
    snapshot: &ConversationSnapshot,
    phase_of: impl Fn(&str) -> ApprovalPhase,
    now: SystemTime,
) -> (Vec<MessageWithParts>, Vec<PendingApproval>) {
    let context = snapshot.context_id.as_ref().map_or("new", |id| id.as_str());
    let mut draft = Draft::new(snapshot.agent.as_str());
    draft.reasoning = reasoning(&snapshot.events);
    let times = super::fold_times::times(&snapshot.events);
    for item in &snapshot.transcript {
        match *item {
            TranscriptItem::Sent { index } => {
                if let Some(sent) = at(&snapshot.sent, index) {
                    draft.sent(sent, sent.at.timestamp_millis());
                }
            },
            TranscriptItem::Message { index } => {
                if let Some(message) = at(&snapshot.messages, index) {
                    draft.message(message, &times);
                }
            },
            TranscriptItem::Tool { index } => {
                if let Some(tool) = at(&snapshot.tools, index) {
                    draft.tool(tool, &times);
                }
            },
        }
    }
    draft.hold(&snapshot.held);
    let approvals = held(&snapshot.held, &phase_of, now);
    (build(context, draft), approvals)
}

/// A run's served events folded into its messages, in the order served.
#[must_use]
pub fn run(context: &str, agent: &str, events: &[SessionEvent]) -> Vec<MessageWithParts> {
    let mut draft = Draft::new(agent);
    for event in events {
        let Some(agui) = event.agui() else {
            continue;
        };
        draft.event(&agui, ms(event.at));
    }
    build(context, draft)
}

fn at<T>(items: &[T], index: u32) -> Option<&T> {
    usize::try_from(index).ok().and_then(|i| items.get(i))
}

// Why: a reasoning event names no message; it belongs to the reply that
// starts after it, so it is held by that reply's id.
fn reasoning(events: &[SessionEvent]) -> Vec<(String, String)> {
    let mut waiting = String::new();
    let mut out = Vec::new();
    for event in events {
        match event.agui() {
            Some(AgUiEvent::Custom { payload, .. }) => {
                if let Some(text) = thought(&payload) {
                    waiting.push_str(&text);
                }
            },
            Some(AgUiEvent::TextMessageStart { payload, .. })
                if payload.role == MessageRole::Assistant && !waiting.is_empty() =>
            {
                out.push((
                    payload.message_id.as_str().to_owned(),
                    std::mem::take(&mut waiting),
                ));
            },
            _ => {},
        }
    }
    out
}

/// The text of a custom event that carries the model's reasoning.
pub(super) fn thought(payload: &CustomPayload) -> Option<String> {
    let CustomPayload::Generic(custom) = payload else {
        return None;
    };
    let name = custom.name.to_ascii_lowercase();
    if !(name.contains("reasoning") || name.contains("thinking")) {
        return None;
    }
    custom.value.as_str().map(str::to_owned)
}

fn held(
    calls: &[HeldCall],
    phase_of: &impl Fn(&str) -> ApprovalPhase,
    now: SystemTime,
) -> Vec<PendingApproval> {
    let now = DateTime::<Utc>::from(now);
    calls
        .iter()
        .map(|call| {
            let id = call.call_id.as_str().to_owned();
            let mut held = PendingApproval::new(
                id.as_str(),
                PermissionRequest {
                    permission: call.tool.clone(),
                    patterns: (!call.summary.is_empty())
                        .then(|| call.summary.clone())
                        .into_iter()
                        .collect(),
                    always: Vec::new(),
                    title: call.tool.clone(),
                    metadata: Default::default(),
                },
                ApprovalFacts {
                    agent: None,
                    rule: None,
                    lapses_in_ms: Some((call.expires_at - now).num_milliseconds()),
                    decided_at_ms: None,
                },
            );
            held.phase = phase_of(&id);
            held
        })
        .collect()
}
