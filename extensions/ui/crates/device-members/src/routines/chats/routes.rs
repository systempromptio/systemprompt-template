//! [`CloudChats`] as [`ChatsApi`]: one route per operation.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use async_trait::async_trait;
use reqwest::Method;

use super::api::ChatsApi;
use super::client::{CloudChats, Exchange, encoded};
use super::error::ChatsError;
use super::events::ChatLogEvent;
use super::ids::{ChatMessageId, ChatThreadId};
use super::wire::{
    ChatChangesPage, ChatMessagesPage, ChatModels, ChatPromptAccepted, ChatPromptRequest,
    ChatThread, ThreadPatch,
};

#[async_trait]
impl ChatsApi for CloudChats {
    async fn changes(
        &self,
        since: Option<&str>,
        limit: Option<u32>,
    ) -> Result<ChatChangesPage, ChatsError> {
        let mut query = Vec::new();
        if let Some(since) = since {
            query.push(("since", since.to_owned()));
        }
        if let Some(limit) = limit {
            query.push(("limit", limit.to_string()));
        }
        let url = self.url(&["changes"], &query)?;
        self.json(Exchange {
            method: Method::GET,
            url,
            body: None,
            revision: None,
        })
        .await
    }

    async fn create_thread(
        &self,
        id: &ChatThreadId,
        patch: &ThreadPatch,
    ) -> Result<ChatThread, ChatsError> {
        let url = self.url(&["threads", id.as_str()], &[])?;
        self.json(Exchange {
            method: Method::PUT,
            url,
            body: encoded(patch)?,
            revision: None,
        })
        .await
    }

    async fn update_thread(
        &self,
        id: &ChatThreadId,
        revision: i64,
        patch: &ThreadPatch,
    ) -> Result<ChatThread, ChatsError> {
        let url = self.url(&["threads", id.as_str()], &[])?;
        self.json(Exchange {
            method: Method::PUT,
            url,
            body: encoded(patch)?,
            revision: Some(revision),
        })
        .await
    }

    async fn delete_thread(
        &self,
        id: &ChatThreadId,
        revision: i64,
    ) -> Result<ChatThread, ChatsError> {
        let url = self.url(&["threads", id.as_str()], &[])?;
        self.json(Exchange {
            method: Method::DELETE,
            url,
            body: None,
            revision: Some(revision),
        })
        .await
    }

    async fn messages(
        &self,
        id: &ChatThreadId,
        before: Option<&ChatMessageId>,
        limit: Option<u32>,
    ) -> Result<ChatMessagesPage, ChatsError> {
        let mut query = Vec::new();
        if let Some(before) = before {
            query.push(("before", before.as_str().to_owned()));
        }
        if let Some(limit) = limit {
            query.push(("limit", limit.to_string()));
        }
        let url = self.url(&["threads", id.as_str(), "messages"], &query)?;
        self.json(Exchange {
            method: Method::GET,
            url,
            body: None,
            revision: None,
        })
        .await
    }

    async fn prompt(
        &self,
        id: &ChatThreadId,
        prompt: &ChatPromptRequest,
    ) -> Result<ChatPromptAccepted, ChatsError> {
        let url = self.url(&["threads", id.as_str(), "prompt"], &[])?;
        self.json(Exchange {
            method: Method::POST,
            url,
            body: encoded(prompt)?,
            revision: None,
        })
        .await
    }

    async fn interrupt(&self, id: &ChatThreadId) -> Result<(), ChatsError> {
        let url = self.url(&["threads", id.as_str(), "interrupt"], &[])?;
        self.exchange(Exchange {
            method: Method::POST,
            url,
            body: None,
            revision: None,
        })
        .await
        .map(drop)
    }

    async fn models(&self) -> Result<ChatModels, ChatsError> {
        let url = self.url(&["models"], &[])?;
        self.json(Exchange {
            method: Method::GET,
            url,
            body: None,
            revision: None,
        })
        .await
    }

    async fn replay(&self, id: &ChatThreadId, after: i64) -> Result<Vec<ChatLogEvent>, ChatsError> {
        let url = self.url(
            &["threads", id.as_str(), "log"],
            &[("after", after.to_string())],
        )?;
        let (_, body) = self
            .exchange(Exchange {
                method: Method::GET,
                url,
                body: None,
                revision: None,
            })
            .await?;
        super::log::decode_replay(&body)
    }
}
