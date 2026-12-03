//! Team messaging: direct messages and channels for a small team.
//!
//! [`MessagingExtension`] contributes four tables (`msg_conversations`,
//! `msg_members`, `msg_messages`, `msg_attachments`), the `#team` seed, the
//! user purge and owner reassignment declarations, the notification router and
//! resource visibility for `message.posted`, and one route set under
//! `/api/messaging`. Realtime delivery is a Postgres `NOTIFY` on every write,
//! fanned out on each replica by [`realtime::MessagingNotifier`] to the open
//! event streams of that replica.

mod error;
mod extension;
mod grants;
mod handlers;
mod ids;
mod mcp;
mod models;
mod notify;
mod realtime;
mod repository;
mod service;

pub use error::MessagingError;
pub use extension::MessagingExtension;
pub use ids::{ChatMessageId, ConversationId};

#[doc(hidden)]
pub mod rules {
    pub use crate::models::{MAX_BODY_CHARS, checked_body, checked_channel_name, mentioned_names};
    pub use crate::notify::excerpt_of;
    pub use crate::service::dm_key;
}
