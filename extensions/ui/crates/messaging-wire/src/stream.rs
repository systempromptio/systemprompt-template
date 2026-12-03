//! The frames of the caller's server-sent event stream.
//!
//! `ready` opens the stream with the caller's unread total (`{"unread":N}`),
//! `conversation` names a conversation that changed (its id as the data) and
//! `resync` asks the client to re-read everything (`{}`). A client parses an
//! (event name, data) pair with `StreamFrame::try_from`.

use serde::Deserialize;

use crate::ids::ConversationId;

pub const READY: &str = "ready";
pub const CONVERSATION: &str = "conversation";
pub const RESYNC: &str = "resync";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamFrame {
    Ready { unread: i64 },
    Conversation(ConversationId),
    Resync,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownFrame {
    pub event: String,
}

impl std::fmt::Display for UnknownFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "an unreadable messaging stream frame: {}", self.event)
    }
}

impl std::error::Error for UnknownFrame {}

#[derive(Deserialize)]
struct ReadyData {
    #[serde(default)]
    unread: i64,
}

impl TryFrom<(&str, &str)> for StreamFrame {
    type Error = UnknownFrame;

    fn try_from((event, data): (&str, &str)) -> Result<Self, Self::Error> {
        let unknown = || UnknownFrame {
            event: event.to_owned(),
        };
        match event {
            READY => serde_json::from_str::<ReadyData>(data)
                .ok()
                .map(|ready| Self::Ready {
                    unread: ready.unread,
                })
                .ok_or_else(unknown),
            CONVERSATION => {
                let id = data.trim();
                if id.is_empty() {
                    Err(unknown())
                } else {
                    Ok(Self::Conversation(ConversationId::new(id)))
                }
            },
            RESYNC => Ok(Self::Resync),
            _ => Err(unknown()),
        }
    }
}
