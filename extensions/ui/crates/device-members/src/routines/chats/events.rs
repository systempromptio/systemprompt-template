//! The live events of a reply, as the thread's `/log` stream carries them.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use serde::{Deserialize, Serialize};

// JSON: an event's data is the OpenCode event body for its type; the client
// keeps it as it came and reads the types it knows through `ChatEventBody`.
use serde_json::{Map, Value};

use super::ids::{ChatMessageId, ChatThreadId};

/// Where an event belongs in the durable log of its thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatEventDurable {
    #[serde(rename = "aggregateID")]
    pub aggregate_id: ChatThreadId,
    pub seq: i64,
    pub version: u32,
}

/// The directory an event is located in (always empty for a cloud chat).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatEventLocation {
    pub directory: String,
}

/// One event of a thread's log; `seq` is the stream's id, used to resume.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatLogEvent {
    pub id: String,
    pub created: i64,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<ChatEventLocation>,
    // JSON: the event body for its type, kept lossless.
    pub data: Map<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub durable: Option<ChatEventDurable>,
}

/// What an event says, for the types a view acts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatEventBody {
    ExecutionStarted { reply: ChatMessageId },
    TextDelta { reply: ChatMessageId, delta: String },
    TextEnded { reply: ChatMessageId, text: String },
    ExecutionSucceeded,
    ExecutionFailed { error_type: Option<String> },
    ExecutionInterrupted,
    Other,
}

impl ChatLogEvent {
    pub fn is_terminal(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "session.execution.succeeded"
                | "session.execution.failed"
                | "session.execution.interrupted"
        )
    }

    pub fn body(&self) -> ChatEventBody {
        let field = |key: &str| {
            self.data
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        let reply = field("assistantMessageID").map(ChatMessageId::new);
        match (self.kind.as_str(), reply) {
            ("session.execution.started", Some(reply)) => ChatEventBody::ExecutionStarted { reply },
            ("session.text.delta", Some(reply)) => ChatEventBody::TextDelta {
                reply,
                delta: field("delta").unwrap_or_default(),
            },
            ("session.text.ended", Some(reply)) => ChatEventBody::TextEnded {
                reply,
                text: field("text").unwrap_or_default(),
            },
            ("session.execution.succeeded", _) => ChatEventBody::ExecutionSucceeded,
            ("session.execution.failed", _) => ChatEventBody::ExecutionFailed {
                error_type: self
                    .data
                    .get("error")
                    .and_then(|error| error.get("type"))
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            },
            ("session.execution.interrupted", _) => ChatEventBody::ExecutionInterrupted,
            _ => ChatEventBody::Other,
        }
    }
}
