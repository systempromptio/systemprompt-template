//! [`ChatsApi`]: the cloud chats operations a view calls, over HTTP or the fake.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use async_trait::async_trait;

use super::error::ChatsError;
use super::events::ChatLogEvent;
use super::ids::{ChatMessageId, ChatThreadId};
use super::wire::{
    ChatChangesPage, ChatMessagesPage, ChatModels, ChatPromptAccepted, ChatPromptRequest,
    ChatThread, ThreadPatch,
};

/// The cloud chats of one account.
///
/// Held as `dyn ChatsApi` by views and tests alike, hence `#[async_trait]`.
#[async_trait]
pub trait ChatsApi: Send + Sync {
    async fn changes(
        &self,
        since: Option<&str>,
        limit: Option<u32>,
    ) -> Result<ChatChangesPage, ChatsError>;

    async fn create_thread(
        &self,
        id: &ChatThreadId,
        patch: &ThreadPatch,
    ) -> Result<ChatThread, ChatsError>;

    async fn update_thread(
        &self,
        id: &ChatThreadId,
        revision: i64,
        patch: &ThreadPatch,
    ) -> Result<ChatThread, ChatsError>;

    async fn delete_thread(
        &self,
        id: &ChatThreadId,
        revision: i64,
    ) -> Result<ChatThread, ChatsError>;

    async fn messages(
        &self,
        id: &ChatThreadId,
        before: Option<&ChatMessageId>,
        limit: Option<u32>,
    ) -> Result<ChatMessagesPage, ChatsError>;

    async fn prompt(
        &self,
        id: &ChatThreadId,
        prompt: &ChatPromptRequest,
    ) -> Result<ChatPromptAccepted, ChatsError>;

    async fn interrupt(&self, id: &ChatThreadId) -> Result<(), ChatsError>;

    async fn models(&self) -> Result<ChatModels, ChatsError>;

    async fn replay(&self, id: &ChatThreadId, after: i64) -> Result<Vec<ChatLogEvent>, ChatsError>;
}
