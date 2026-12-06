//! The open conversation.
//!
//! From the client's snapshot to the transcript the Conversation section hears,
//! with my lines drawn once, tool calls with what they were asked, held calls
//! as Approvals rows, and why a session stopped.

use systemprompt_mobile::{
    ChatSendFault, ConversationSnapshot, HeldCall, StreamPhase, TranscriptItem,
};
use systemprompt_models::agui::{AgUiEvent, MessageRole};
use systemprompt_ui_sections::approvals::model::WaitingApproval;
use systemprompt_ui_sections::conversation::lines::{Heard, fold};
use systemprompt_ui_sections::conversation::model::{ToolCall, ToolStanding};
use systemprompt_ui_sections::conversation::transcript::{Transcript, TranscriptLoad, Turn};
use systemprompt_ui_sections::conversation::{self, ConversationAnswer, ConversationProblem};
use systemprompt_ui_sections::row::RowRef;

use super::chat::row_ref;
use super::faults::FaultWords as F;
use super::queue::stream_connection;
use super::words::{fault_words, phase};
use crate::clock::{absolute, elapsed};
use crate::model::ListPhase;
use crate::route::Screen;
use crate::state::{Intent, PhoneState};
use super::artifact_cards::{artifact_refs, place_cards};
use crate::state::artifact;
use systemprompt_ui_components::locale::{Catalogue, Locale};

// Why: how much of a tool call's arguments its row shows.
const DETAIL_CHARS: usize = 400;

fn at(index: u32) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}

fn detail(arguments: &str) -> String {
    let trimmed = arguments.trim();
    if trimmed == "{}" {
        return String::new();
    }
    trimmed.chars().take(DETAIL_CHARS).collect()
}

// Why: core's session stream opens with a MESSAGES_SNAPSHOT that holds what
// this device sent as the session's own user messages, and core then drops
// its sent entries from the transcript; a stream opened before the prompt
// was recorded carries it again as a live user message beside the sent
// entry. A user message is my line unless a sent entry already drew it.
fn entries(snapshot: &ConversationSnapshot) -> Vec<Heard> {
    let mut drawn: Vec<&str> = snapshot
        .transcript
        .iter()
        .filter_map(|item| match item {
            TranscriptItem::Sent { index } => snapshot.sent.get(at(*index)),
            _ => None,
        })
        .map(|sent| sent.text.trim())
        .collect();
    snapshot
        .transcript
        .iter()
        .filter_map(|item| match *item {
            TranscriptItem::Sent { index } => {
                snapshot.sent.get(at(index)).map(|sent| Heard::Mine {
                    text: sent.text.clone(),
                    at: Some(absolute(sent.at)),
                })
            },
            TranscriptItem::Message { index } => {
                let message = snapshot.messages.get(at(index))?;
                if message.role != MessageRole::User {
                    return Some(Heard::Reply {
                        text: message.text.clone(),
                        complete: message.complete,
                    });
                }
                let text = message.text.trim();
                if let Some(seen) = drawn.iter().position(|sent| *sent == text) {
                    drawn.remove(seen);
                    return None;
                }
                let sent = snapshot.sent.iter().find(|sent| sent.text.trim() == text);
                Some(Heard::Mine {
                    text: message.text.clone(),
                    at: sent.map(|sent| absolute(sent.at)),
                })
            },
            TranscriptItem::Tool { index } => snapshot.tools.get(at(index)).map(|tool| {
                Heard::Tool(ToolCall {
                    name: tool.name.clone(),
                    detail: detail(&tool.arguments),
                    standing: if tool.finished {
                        ToolStanding::Done
                    } else {
                        ToolStanding::Running
                    },
                })
            }),
        })
        .collect()
}

fn send_fault(locale: Locale, fault: &ChatSendFault) -> Option<String> {
    let key = match fault {
        ChatSendFault::Empty => return None,
        ChatSendFault::AttachmentsUploading => F::AttachmentUploading,
        ChatSendFault::AttachmentsRefused => F::AttachmentRefused,
        ChatSendFault::AttachmentsAfterStart => F::AttachmentsFirstOnly,
        ChatSendFault::RemoteUserAtLimit => F::RemoteUserAtLimit,
        ChatSendFault::RemoteNodeAtLimit => F::RemoteNodeAtLimit,
        ChatSendFault::RemoteNotRunning => F::RemoteNotRunning,
        ChatSendFault::RemoteOtherNode => F::RemoteOtherNode,
        ChatSendFault::RunFailed { .. } => F::SessionError,
        ChatSendFault::Refused { fault } => return Some(fault_words(locale, fault)),
    };
    Some(key.text(locale).to_owned())
}

// Why: core names why a run stopped by its RUN_ERROR code.
fn run_error(code: Option<&str>) -> F {
    match code {
        Some("role_failed") => F::AgentStopped,
        Some("role_refused") => F::AgentNotStarted,
        Some("role_timed_out") => F::AgentTimedOut,
        Some("written_bytes_exceeded") => F::WroteTooMuch,
        _ => F::SessionError,
    }
}

// Why: core's session stream ends at the session's end without saying how it
// ended; a RUN_ERROR in the log says why, and a log that ends on my line was
// never answered (a session swept after its server stopped records no event).
fn ended(locale: Locale, snapshot: &ConversationSnapshot, last_is_mine: bool) -> Option<String> {
    let error = snapshot
        .events
        .iter()
        .rev()
        .find_map(|event| match event.agui() {
            Some(AgUiEvent::RunError { payload, .. }) => Some(payload.code),
            _ => None,
        });
    if let Some(code) = error {
        return Some(run_error(code.as_deref()).text(locale).to_owned());
    }
    (snapshot.stream == StreamPhase::Finished && last_is_mine)
        .then(|| F::NoReply.text(locale).to_owned())
}

// Why: a call the approvals queue already lists is that row (it knows what
// the allow widens and whether a lasting allow is offered); one it has not
// read yet is built from what the conversation holds, with no lasting allow
// until the queue says one is offered.
fn held(s: &PhoneState, call: &HeldCall, agent: &str) -> WaitingApproval {
    let id = RowRef(call.call_id.to_string());
    if let Some(listed) = s.approvals.waiting(&id) {
        return listed.clone();
    }
    WaitingApproval {
        call: id,
        tool: call.tool.clone(),
        summary: call.summary.clone(),
        agent: agent.to_owned(),
        asked: elapsed(s.now, call.requested_at),
        lapses_in_ms: (call.expires_at - s.now).num_milliseconds(),
        widening: None,
        rule: None,
        lasting_offered: false,
    }
}

fn turn(snapshot: &ConversationSnapshot) -> Turn {
    let live = matches!(snapshot.stream, StreamPhase::Live | StreamPhase::Connecting);
    let writing = snapshot.messages.last().is_some_and(|m| !m.complete);
    if snapshot.stopping {
        Turn::Stopping
    } else if live && writing {
        Turn::Streaming
    } else if snapshot.sending {
        Turn::Sending
    } else {
        Turn::Idle
    }
}

#[must_use]
pub fn conversation(s: &PhoneState, snapshot: &ConversationSnapshot) -> Transcript {
    let entries = entries(snapshot);
    let last_is_mine = matches!(entries.last(), Some(Heard::Mine { .. }));
    let entries = place_cards(s, entries);
    let agent = snapshot.agent.to_string();
    let conversation = snapshot.context_id.as_ref().map(row_ref);
    let title = conversation
        .as_ref()
        .and_then(|row| s.conversation.sessions.row(row))
        .map(|row| row.title.clone());
    let fault = snapshot
        .send_fault
        .as_ref()
        .and_then(|fault| send_fault(s.locale, fault));
    let fault = fault.or_else(|| {
        snapshot
            .control_fault
            .as_ref()
            .map(|fault| fault_words(s.locale, fault))
    });
    Transcript {
        conversation,
        title: title.unwrap_or_default(),
        load: match phase(s.locale, &snapshot.phase) {
            ListPhase::Loading => TranscriptLoad::Loading,
            ListPhase::Error { cause, .. } if entries.is_empty() => {
                TranscriptLoad::Failed { cause }
            },
            _ => TranscriptLoad::Ready,
        },
        ended: ended(s.locale, snapshot, last_is_mine),
        held: snapshot
            .held
            .iter()
            .map(|call| held(s, call, &agent))
            .collect(),
        turn: turn(snapshot),
        sent: snapshot.sent.len(),
        send_failed: fault.map(ConversationProblem::Said),
        lines: fold(entries),
        agent,
        settled: 0,
    }
}

// Why: a conversation the instance has just named is not in the list yet;
// the list is read again so its row, and its menu, exist.
pub(super) fn changed(s: &mut PhoneState, snapshot: &ConversationSnapshot) {
    s.chat_connection = stream_connection(&snapshot.stream);
    match snapshot.context_id.as_ref() {
        Some(context) => artifact::enter(s, context),
        None => artifact::leave(s),
    }
    let at = entries(snapshot).len();
    artifact::hear_refs(s, artifact_refs(snapshot), at);
    let next = conversation(s, snapshot);
    let named = next.conversation.clone();
    let unnamed = s
        .conversation
        .open
        .as_ref()
        .is_some_and(|open| open.conversation.is_none());
    let titled = s.conversation.sessions.derived.len();
    conversation::answer(s, ConversationAnswer::Transcript(Box::new(next)));
    if s.conversation.sessions.derived.len() != titled {
        s.keep_titles();
    }
    s.settle_conversation();
    let unlisted = named.is_some_and(|row| {
        s.conversation.is_open(&row) && s.conversation.sessions.row(&row).is_none()
    });
    if unnamed && unlisted {
        s.send(Intent::Refresh(Screen::Chat));
    }
}
