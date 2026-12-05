//! Cloud chats: conversations that live in the account's instance.
//!
//! The instance's chats routes (at the path the host configures) hold every
//! thread, its messages and the live events of a running reply, so every
//! device reads the same chats. [`ChatsApi`] is what a view calls:
//! [`CloudChats`] over HTTP with the account's JWT, [`FakeChats`] in memory. A
//! reply is followed live with [`CloudChats::follow`] ([`ChatLogStream`]) or
//! read back with [`ChatsApi::replay`].
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

mod api;
mod client;
mod error;
mod events;
mod fake;
mod fake_reply;
mod fake_state;
pub(crate) mod ids;
mod log;
mod routes;
mod sse;
mod wire;

pub use api::ChatsApi;
pub use client::CloudChats;
pub use error::ChatsError;
pub use events::{ChatEventBody, ChatEventDurable, ChatEventLocation, ChatLogEvent};
pub use fake::FakeChats;
pub use ids::{ChatMessageId, ChatProviderId, ChatThreadId};
pub use log::{ChatLogStream, decode_replay};
pub use sse::{ChatSseDecoder, ChatSseFrame};
pub use wire::{
    ChatChangesPage, ChatFault, ChatFaultDetail, ChatMessagesPage, ChatModelInfo, ChatModelLimit,
    ChatModelRef, ChatModels, ChatPromptAccepted, ChatPromptPart, ChatPromptPartKind,
    ChatPromptRequest, ChatProvider, ChatRole, ChatThread, ChatThreadTimes, CloudChatMessage,
    ThreadPatch,
};
