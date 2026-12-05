//! How [`FakeChats`](super::FakeChats) answers a prompt: the messages and the
//! events of one reply.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use serde_json::{Map, Value, json};

use super::error::ChatsError;
use super::events::ChatLogEvent;
use super::fake_state::FakeChatsState;
use super::ids::{ChatMessageId, ChatThreadId};
use super::wire::{ChatPromptAccepted, ChatPromptRequest, ChatRole, CloudChatMessage};

impl FakeChatsState {
    pub(super) fn prompt(
        &mut self,
        id: &ChatThreadId,
        prompt: &ChatPromptRequest,
    ) -> Result<ChatPromptAccepted, ChatsError> {
        self.live(id)?;
        let sent = &prompt.message_id;
        let reply_id = ChatMessageId::new(format!("{sent}_reply"));
        if self
            .messages
            .iter()
            .any(|(owner, message)| owner == id && &message.id == sent)
        {
            return Ok(ChatPromptAccepted {
                assistant_message_id: reply_id,
            });
        }
        let text: String = prompt.parts.iter().map(|part| part.text.as_str()).collect();
        self.message(id, prompt.message_id.clone(), ChatRole::User, &text);
        let reply = if self.reply.is_empty() {
            text
        } else {
            self.reply.clone()
        };
        let ids = json!({ "sessionID": id, "assistantMessageID": reply_id });
        self.event(id, "session.execution.started", ids.clone());
        let mut delta = ids.clone();
        delta["delta"] = Value::from(reply.as_str());
        self.event(id, "session.text.delta", delta);
        let mut ended = ids;
        ended["text"] = Value::from(reply.as_str());
        self.event(id, "session.text.ended", ended);
        self.event(
            id,
            "session.execution.succeeded",
            json!({ "sessionID": id }),
        );
        self.message(id, reply_id.clone(), ChatRole::Assistant, &reply);
        Ok(ChatPromptAccepted {
            assistant_message_id: reply_id,
        })
    }

    // JSON: an event body, as the instance stores it.
    pub(super) fn event(&mut self, thread: &ChatThreadId, kind: &str, data: Value) {
        let at = self.tick();
        let seq = self
            .events
            .iter()
            .filter(|(owner, _, _)| owner == thread)
            .count() as i64
            + 1;
        let data = match data {
            Value::Object(map) => map,
            _ => Map::new(),
        };
        self.events.push((
            thread.clone(),
            seq,
            ChatLogEvent {
                id: format!("evt_{seq}"),
                created: at.timestamp_millis(),
                kind: kind.to_owned(),
                location: None,
                data,
                durable: None,
            },
        ));
    }

    pub(super) fn message(
        &mut self,
        thread: &ChatThreadId,
        id: ChatMessageId,
        role: ChatRole,
        text: &str,
    ) {
        let mut document = Map::new();
        document.insert(
            "parts".to_owned(),
            json!([{ "type": "text", "text": text }]),
        );
        self.messages
            .push((thread.clone(), CloudChatMessage { id, role, document }));
    }
}
