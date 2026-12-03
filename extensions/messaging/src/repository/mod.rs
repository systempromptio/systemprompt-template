//! SQL over the four messaging tables; nothing else in the crate names a pool.
//!
//! [`ConversationRepository`] owns conversations, members, read state and the
//! realtime `NOTIFY`; [`MessageRepository`] owns messages and attachments.
//! A write that must land with its notification takes a [`MessagingTx`] from
//! [`ConversationRepository::begin`] and runs every step on it.

mod conversations;
mod feed;
mod grants;
mod messages;
mod rows;
#[cfg(feature = "agent-replies")]
mod turns;
mod writes;

pub(crate) use conversations::{ConversationRepository, NewConversation};
pub(crate) use messages::{MessageRepository, NewMessage};
pub(crate) use rows::{
    AccessRow, ConversationHeadRow, ConversationRow, MemberRow, MessageRow, NewestRow,
    PendingGrantRow, UnreadRow,
};

#[cfg(feature = "agent-replies")]
pub(crate) use turns::ResponderLock;

pub(crate) type MessagingTx = sqlx::Transaction<'static, sqlx::Postgres>;

pub(crate) const EVENTS_CHANNEL: &str = "msg_events";
