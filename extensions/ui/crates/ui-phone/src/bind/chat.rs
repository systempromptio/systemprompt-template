//! Chat: the past conversations and one conversation.

use systemprompt_mobile::{
    ChatHistorySnapshot, ChatSendFault, ConversationSnapshot, ConversationStatus, StreamPhase,
    TranscriptItem,
};
use systemprompt_models::agui::MessageRole;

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
            id: past.context_id.to_string(),
            title: past.title.clone(),
            mode: "Chat".to_owned(),
            tone: status_tone(&past.status),
            run: false,
            updated_at: past.updated_at,
        })
        .collect();
}

fn line(snapshot: &ConversationSnapshot, item: TranscriptItem) -> Option<ChatLine> {
    let at = |index: u32| usize::try_from(index).unwrap_or(usize::MAX);
    match item {
        TranscriptItem::Sent { index } => snapshot.sent.get(at(index)).map(|sent| ChatLine::Me {
            text: sent.text.clone(),
            at: sent.at,
        }),
        TranscriptItem::Message { index } => snapshot
            .messages
            .get(at(index))
            .filter(|message| message.role != MessageRole::User)
            .map(|message| ChatLine::Agent {
                text: message.text.clone(),
                complete: message.complete,
            }),
        TranscriptItem::Tool { index } => {
            snapshot.tools.get(at(index)).map(|tool| ChatLine::Tool {
                name: tool.name.clone(),
                finished: tool.finished,
            })
        },
    }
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

/// The conversation as the chat screen draws it.
#[must_use]
pub fn conversation(snapshot: &ConversationSnapshot, agents: &[String]) -> ChatModel {
    ChatModel {
        agent: snapshot.agent.to_string(),
        agents: agents.to_vec(),
        open: true,
        phase: phase(&snapshot.phase),
        lines: snapshot
            .transcript
            .iter()
            .filter_map(|item| line(snapshot, *item))
            .collect(),
        held: snapshot
            .held
            .iter()
            .map(|held| HeldCard {
                id: held.call_id.to_string(),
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
        session: None,
    }
}
