//! [`ChatLogStream`]: a followed `/log`, read one event at a time.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use super::error::ChatsError;
use super::events::ChatLogEvent;
use super::sse::{ChatSseDecoder, ChatSseFrame};

/// A thread's live log; `last_seq` is what a reconnect resumes after.
#[derive(Debug)]
pub struct ChatLogStream {
    response: reqwest::Response,
    decoder: ChatSseDecoder,
    ready: std::collections::VecDeque<ChatSseFrame>,
    last_seq: i64,
}

impl ChatLogStream {
    pub(crate) fn new(response: reqwest::Response, after: i64) -> Self {
        Self {
            response,
            decoder: ChatSseDecoder::new(),
            ready: std::collections::VecDeque::new(),
            last_seq: after,
        }
    }

    pub const fn last_seq(&self) -> i64 {
        self.last_seq
    }

    pub async fn next(&mut self) -> Option<Result<ChatLogEvent, ChatsError>> {
        loop {
            if let Some(frame) = self.ready.pop_front() {
                match accept(&frame, self.last_seq) {
                    Some(Ok((seq, event))) => {
                        self.last_seq = seq;
                        return Some(Ok(event));
                    },
                    Some(Err(error)) => return Some(Err(error)),
                    None => continue,
                }
            }
            match self.response.chunk().await {
                Ok(Some(bytes)) => self.ready.extend(self.decoder.push(&bytes)),
                Ok(None) => return None,
                Err(error) => {
                    return Some(Err(ChatsError::Instance(
                        systemprompt::device::client::ClientError::Unreachable {
                            endpoint: "chats log",
                            cause: systemprompt::device::client::TransportFailure::Request(
                                error.without_url(),
                            ),
                        },
                    )));
                },
            }
        }
    }
}

pub fn decode_replay(body: &[u8]) -> Result<Vec<ChatLogEvent>, ChatsError> {
    let mut decoder = ChatSseDecoder::new();
    let mut frames = decoder.push(body);
    frames.extend(decoder.push(b"\n\n"));
    let mut last = i64::MIN;
    let mut events = Vec::new();
    for frame in frames {
        if let Some(accepted) = accept(&frame, last) {
            let (seq, event) = accepted?;
            last = seq;
            events.push(event);
        }
    }
    Ok(events)
}

fn accept(frame: &ChatSseFrame, last: i64) -> Option<Result<(i64, ChatLogEvent), ChatsError>> {
    let event = match serde_json::from_str::<ChatLogEvent>(&frame.data) {
        Ok(event) => event,
        Err(_unreadable) => {
            return Some(Err(ChatsError::Protocol {
                what: "a log event does not have its shape",
            }));
        },
    };
    let seq = frame
        .id
        .as_deref()
        .and_then(|id| id.parse().ok())
        .or_else(|| event.durable.as_ref().map(|durable| durable.seq))
        .unwrap_or_else(|| last.saturating_add(1));
    (seq > last).then_some(Ok((seq, event)))
}
