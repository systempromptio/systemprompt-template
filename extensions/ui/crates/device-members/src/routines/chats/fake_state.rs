//! The state behind [`FakeChats`](super::FakeChats): threads, messages and
//! events, changed as the instance changes them.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use chrono::{DateTime, Duration, Utc};

use super::error::ChatsError;
use super::events::ChatLogEvent;
use super::ids::{ChatMessageId, ChatThreadId};
use super::wire::{
    ChatChangesPage, ChatMessagesPage, ChatModels, ChatThread, ChatThreadTimes, CloudChatMessage,
    ThreadPatch,
};

const PAGE: usize = 50;

#[derive(Debug)]
pub(super) struct FakeChatsState {
    pub(super) clock: DateTime<Utc>,
    pub(super) seq: i64,
    pub(super) threads: Vec<(i64, ChatThread)>,
    pub(super) messages: Vec<(ChatThreadId, CloudChatMessage)>,
    pub(super) events: Vec<(ChatThreadId, i64, ChatLogEvent)>,
    pub(super) reply: String,
    pub(super) models: ChatModels,
}

impl FakeChatsState {
    pub(super) fn tick(&mut self) -> DateTime<Utc> {
        self.clock += Duration::seconds(1);
        self.seq += 1;
        self.clock
    }

    pub(super) fn live(&self, id: &ChatThreadId) -> Result<ChatThread, ChatsError> {
        self.threads
            .iter()
            .find(|(_, thread)| &thread.id == id && !thread.deleted)
            .map(|(_, thread)| thread.clone())
            .ok_or(ChatsError::NotFound)
    }

    fn write(&mut self, thread: ChatThread) -> ChatThread {
        let seq = self.seq;
        self.threads.retain(|(_, kept)| kept.id != thread.id);
        self.threads.push((seq, thread.clone()));
        thread
    }

    fn checked(&self, id: &ChatThreadId, revision: i64) -> Result<ChatThread, ChatsError> {
        let current = self
            .threads
            .iter()
            .find(|(_, thread)| &thread.id == id)
            .map(|(_, thread)| thread.clone());
        match current {
            None => Err(ChatsError::NotFound),
            Some(thread) if thread.deleted || thread.revision != revision => {
                Err(ChatsError::Conflict {
                    current: Some(Box::new(thread)),
                })
            },
            Some(thread) => Ok(thread),
        }
    }
}

impl FakeChatsState {
    pub(super) fn changes(&self, since: Option<&str>, limit: Option<u32>) -> ChatChangesPage {
        let after: i64 = since.and_then(|cursor| cursor.parse().ok()).unwrap_or(0);
        let limit = limit.map_or(200, |limit| limit as usize);
        let mut changed: Vec<&(i64, ChatThread)> = self
            .threads
            .iter()
            .filter(|(seq, thread)| *seq > after && (since.is_some() || !thread.deleted))
            .collect();
        changed.sort_by_key(|(seq, _)| *seq);
        let more = changed.len() > limit;
        changed.truncate(limit);
        let cursor = changed.last().map_or(after, |(seq, _)| *seq);
        ChatChangesPage {
            threads: changed
                .into_iter()
                .map(|(_, thread)| thread.clone())
                .collect(),
            cursor: cursor.to_string(),
            more,
        }
    }

    pub(super) fn create_thread(
        &mut self,
        id: &ChatThreadId,
        patch: &ThreadPatch,
    ) -> Result<ChatThread, ChatsError> {
        if let Some((_, current)) = self.threads.iter().find(|(_, thread)| &thread.id == id) {
            return Err(ChatsError::Conflict {
                current: Some(Box::new(current.clone())),
            });
        }
        let at = self.tick();
        Ok(self.write(ChatThread {
            id: id.clone(),
            title: patch.title.clone().unwrap_or_default(),
            model: patch.model.clone(),
            revision: 1,
            time: ChatThreadTimes {
                created: at.timestamp_millis(),
                updated: at.timestamp_millis(),
                archived: None,
            },
            deleted: false,
            created_at: at,
            updated_at: at,
            archived_at: None,
            deleted_at: None,
        }))
    }

    pub(super) fn update_thread(
        &mut self,
        id: &ChatThreadId,
        revision: i64,
        patch: &ThreadPatch,
    ) -> Result<ChatThread, ChatsError> {
        let mut thread = self.checked(id, revision)?;
        if patch == &ThreadPatch::default() {
            return Ok(thread);
        }
        let at = self.tick();
        if let Some(title) = &patch.title {
            thread.title.clone_from(title);
        }
        if patch.model.is_some() {
            thread.model.clone_from(&patch.model);
        }
        if let Some(archived) = patch.archived {
            thread.archived_at = archived.then_some(at);
            thread.time.archived = thread.archived_at.map(|when| when.timestamp_millis());
        }
        thread.revision += 1;
        thread.updated_at = at;
        thread.time.updated = at.timestamp_millis();
        Ok(self.write(thread))
    }

    pub(super) fn delete_thread(
        &mut self,
        id: &ChatThreadId,
        revision: i64,
    ) -> Result<ChatThread, ChatsError> {
        let mut thread = self.checked(id, revision)?;
        let at = self.tick();
        thread.deleted = true;
        thread.title.clear();
        thread.revision += 1;
        thread.deleted_at = Some(at);
        thread.updated_at = at;
        self.messages.retain(|(owner, _)| owner != id);
        self.events.retain(|(owner, _, _)| owner != id);
        Ok(self.write(thread))
    }

    pub(super) fn messages(
        &self,
        id: &ChatThreadId,
        before: Option<&ChatMessageId>,
        limit: Option<u32>,
    ) -> Result<ChatMessagesPage, ChatsError> {
        self.live(id)?;
        let mut newest: Vec<&CloudChatMessage> = self
            .messages
            .iter()
            .filter(|(owner, _)| owner == id)
            .map(|(_, message)| message)
            .rev()
            .collect();
        if let Some(before) = before {
            let Some(at) = newest.iter().position(|message| &message.id == before) else {
                return Ok(ChatMessagesPage {
                    messages: Vec::new(),
                    more: false,
                    before: None,
                });
            };
            newest.drain(..=at);
        }
        let limit = limit.map_or(PAGE, |limit| limit as usize);
        let more = newest.len() > limit;
        newest.truncate(limit);
        Ok(ChatMessagesPage {
            before: more
                .then(|| newest.last().map(|message| message.id.clone()))
                .flatten(),
            messages: newest.into_iter().cloned().collect(),
            more,
        })
    }

    pub(super) fn interrupt(&self, id: &ChatThreadId) -> Result<(), ChatsError> {
        self.live(id).map(drop)
    }

    pub(super) fn models(&self) -> ChatModels {
        self.models.clone()
    }

    pub(super) fn replay(
        &self,
        id: &ChatThreadId,
        after: i64,
    ) -> Result<Vec<ChatLogEvent>, ChatsError> {
        self.live(id)?;
        Ok(self
            .events
            .iter()
            .filter(|(owner, seq, _)| owner == id && *seq > after)
            .map(|(_, _, event)| event.clone())
            .collect())
    }
}
