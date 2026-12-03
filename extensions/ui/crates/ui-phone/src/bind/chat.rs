//! Chat: the past conversations and one conversation.

use systemprompt_mobile::{
    AgentDirectorySnapshot, ChatHistorySnapshot, ChatSendFault, ConversationSnapshot,
    ConversationStatus, StreamPhase, TranscriptItem,
};
use systemprompt_models::agui::{AgUiEvent, MessageRole};

use super::queue::stream_connection;
use super::words::{fault_words, phase};
use crate::model::{ChatLine, ChatModel, HeldCard, HistoryModel, SessionRow, Tone};
use crate::state::PhoneState;

const fn status_tone(status: &ConversationStatus) -> Tone {
    match status {
        ConversationStatus::Running => Tone::Active,
        ConversationStatus::AwaitingApproval => Tone::Waiting,
        ConversationStatus::Completed => Tone::Good,
        ConversationStatus::Failed => Tone::Bad,
        ConversationStatus::Idle | ConversationStatus::Offline | ConversationStatus::Cancelled => {
            Tone::Neutral
        },
    }
}

// Why: a directory not read yet lists nothing, which is not "no agents":
// only a read that answered, or one that lists someone, replaces the list.
pub(super) fn agents(s: &mut PhoneState, snapshot: &AgentDirectorySnapshot) {
    if snapshot.refreshed_at.is_some() || !snapshot.agents.is_empty() {
        s.set_agents(snapshot.agents.iter().map(|a| a.name.clone()).collect());
    }
}

pub(super) fn history(s: &mut PhoneState, snapshot: &ChatHistorySnapshot) {
    s.history = HistoryModel {
        phase: phase(&snapshot.phase),
        agent: snapshot.agent.as_ref().map(ToString::to_string),
        more: snapshot.has_more,
    };
    s.sessions = snapshot
        .conversations
        .iter()
        .map(|past| SessionRow {
            id: past.context_id.clone(),
            title: past.title.clone(),
            mode: "Chat".to_owned(),
            tone: status_tone(&past.status),
            run: false,
            updated_at: past.updated_at,
            agent: past.agent.to_string(),
        })
        .collect();
}

fn at(index: u32) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}

// Why: core's session stream opens with a MESSAGES_SNAPSHOT that holds what
// this device sent as the session's own user messages, and core then drops
// its sent entries from the transcript; a stream opened before the prompt
// was recorded carries it again as a live user message beside the sent
// entry. A user message is my line unless a sent entry already drew it.
fn lines(snapshot: &ConversationSnapshot) -> Vec<ChatLine> {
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
                snapshot.sent.get(at(index)).map(|sent| ChatLine::Me {
                    text: sent.text.clone(),
                    at: Some(sent.at),
                })
            },
            TranscriptItem::Message { index } => {
                let message = snapshot.messages.get(at(index))?;
                if message.role != MessageRole::User {
                    return Some(ChatLine::Agent {
                        text: message.text.clone(),
                        complete: message.complete,
                    });
                }
                let text = message.text.trim();
                if let Some(seen) = drawn.iter().position(|sent| *sent == text) {
                    drawn.remove(seen);
                    return None;
                }
                Some(ChatLine::Me {
                    text: message.text.clone(),
                    at: snapshot
                        .sent
                        .iter()
                        .find(|sent| sent.text.trim() == text)
                        .map(|sent| sent.at),
                })
            },
            TranscriptItem::Tool { index } => {
                snapshot.tools.get(at(index)).map(|tool| ChatLine::Tool {
                    name: tool.name.clone(),
                    finished: tool.finished,
                })
            },
        })
        .collect()
}

fn send_fault(fault: &ChatSendFault) -> Option<String> {
    match fault {
        ChatSendFault::Empty => None,
        ChatSendFault::AttachmentsUploading => {
            Some("An attachment is still uploading. Send when it is done.".to_owned())
        },
        ChatSendFault::AttachmentsRefused => {
            Some("An attachment was refused. Remove it to send.".to_owned())
        },
        ChatSendFault::AttachmentsAfterStart => {
            Some("Attachments go with the first message only.".to_owned())
        },
        ChatSendFault::Refused { fault } => Some(fault_words(fault)),
    }
}

fn run_error_words(code: Option<&str>) -> String {
    match code {
        Some("role_failed") => "The agent stopped before it finished.",
        Some("role_refused") => "The instance could not start the agent in its sandbox.",
        Some("role_timed_out") => "The agent did not answer in time.",
        Some("written_bytes_exceeded") => "The agent wrote more than the session allows.",
        _ => "The session stopped with an error.",
    }
    .to_owned()
}

// Why: core's session stream ends at the session's end without saying how it
// ended; a RUN_ERROR in the log says why, and a log that ends on my line was
// never answered (a session swept after its server stopped records no event).
fn ended(snapshot: &ConversationSnapshot, lines: &[ChatLine]) -> Option<String> {
    let error = snapshot
        .events
        .iter()
        .rev()
        .find_map(|event| match event.agui() {
            Some(AgUiEvent::RunError { payload, .. }) => Some(payload.code),
            _ => None,
        });
    if let Some(code) = error {
        return Some(run_error_words(code.as_deref()));
    }
    let unanswered = matches!(lines.last(), Some(ChatLine::Me { .. }));
    (snapshot.stream == StreamPhase::Finished && unanswered)
        .then(|| "The session ended without a reply.".to_owned())
}

// Why: the lines already on screen when `next` replaces `shown`: those of the
// same conversation (or of the one just started, which the instance names
// with its first snapshot), and all of them for a conversation newly opened,
// so only what arrives while it is watched enters.
pub(super) fn settled(shown: &ChatModel, next: &ChatModel) -> usize {
    let same = match (&shown.context, &next.context) {
        (Some(shown), Some(next)) => shown == next,
        (None, _) => shown.open && shown.session.is_none(),
        (Some(_), None) => false,
    };
    if same {
        shown.lines.len().min(next.lines.len())
    } else {
        next.lines.len()
    }
}

#[must_use]
pub fn conversation(snapshot: &ConversationSnapshot, agents: &[String]) -> ChatModel {
    let lines = lines(snapshot);
    ChatModel {
        ended: ended(snapshot, &lines),
        agent: snapshot.agent.to_string(),
        agents: agents.to_vec(),
        open: true,
        phase: phase(&snapshot.phase),
        lines,
        held: snapshot
            .held
            .iter()
            .map(|held| HeldCard {
                id: held.call_id.clone(),
                tool: held.tool.clone(),
                summary: held.summary.clone(),
                expires_at: held.expires_at,
            })
            .collect(),
        streaming: matches!(snapshot.stream, StreamPhase::Live | StreamPhase::Connecting)
            && snapshot
                .messages
                .last()
                .is_some_and(|message| !message.complete),
        sending: snapshot.sending,
        stopping: snapshot.stopping,
        sent: snapshot.sent.len(),
        connection: stream_connection(&snapshot.stream),
        fault: snapshot
            .send_fault
            .as_ref()
            .and_then(send_fault)
            .or_else(|| snapshot.control_fault.as_ref().map(fault_words)),
        tools_open: Vec::new(),
        settled: 0,
        session: None,
        context: snapshot.context_id.clone(),
    }
}
