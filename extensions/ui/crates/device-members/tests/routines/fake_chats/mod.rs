//! [`FakeChats`]: in-memory cloud chats that answer as the instance does.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use systemprompt_device_members::routines::chats::{
    ChatChangesPage, ChatLogEvent, ChatMessageId, ChatMessagesPage, ChatModels, ChatPromptAccepted,
    ChatPromptRequest, ChatThread, ChatThreadId, ChatsApi, ChatsError, ThreadPatch,
};

use self::state::FakeChatsState;

mod reply;
mod state;

/// In-memory cloud chats for one person: threads, messages and each reply's
/// events.
#[derive(Debug)]
pub(crate) struct FakeChats {
    state: Mutex<FakeChatsState>,
}

impl FakeChats {
    pub(crate) const fn new(clock: DateTime<Utc>, models: ChatModels) -> Self {
        Self {
            state: Mutex::new(FakeChatsState {
                clock,
                seq: 0,
                threads: Vec::new(),
                messages: Vec::new(),
                events: Vec::new(),
                reply: String::new(),
                models,
            }),
        }
    }

    fn state(&self) -> MutexGuard<'_, FakeChatsState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn set_reply(&self, text: impl Into<String>) {
        self.state().reply = text.into();
    }
}

#[async_trait]
impl ChatsApi for FakeChats {
    async fn changes(
        &self,
        since: Option<&str>,
        limit: Option<u32>,
    ) -> Result<ChatChangesPage, ChatsError> {
        Ok(self.state().changes(since, limit))
    }

    async fn create_thread(
        &self,
        id: &ChatThreadId,
        patch: &ThreadPatch,
    ) -> Result<ChatThread, ChatsError> {
        self.state().create_thread(id, patch)
    }

    async fn update_thread(
        &self,
        id: &ChatThreadId,
        revision: i64,
        patch: &ThreadPatch,
    ) -> Result<ChatThread, ChatsError> {
        self.state().update_thread(id, revision, patch)
    }

    async fn delete_thread(
        &self,
        id: &ChatThreadId,
        revision: i64,
    ) -> Result<ChatThread, ChatsError> {
        self.state().delete_thread(id, revision)
    }

    async fn messages(
        &self,
        id: &ChatThreadId,
        before: Option<&ChatMessageId>,
        limit: Option<u32>,
    ) -> Result<ChatMessagesPage, ChatsError> {
        self.state().messages(id, before, limit)
    }

    async fn prompt(
        &self,
        id: &ChatThreadId,
        prompt: &ChatPromptRequest,
    ) -> Result<ChatPromptAccepted, ChatsError> {
        self.state().prompt(id, prompt)
    }

    async fn interrupt(&self, id: &ChatThreadId) -> Result<(), ChatsError> {
        self.state().interrupt(id)
    }

    async fn models(&self) -> Result<ChatModels, ChatsError> {
        Ok(self.state().models())
    }

    async fn replay(&self, id: &ChatThreadId, after: i64) -> Result<Vec<ChatLogEvent>, ChatsError> {
        self.state().replay(id, after)
    }
}
