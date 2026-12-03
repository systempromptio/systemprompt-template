//! SQL over the four messaging tables; nothing else in the crate names a pool.
//!
//! [`ConversationRepository`] owns conversations, members, read state and the
//! realtime `NOTIFY`; [`MessageRepository`] owns messages and attachments;
//! [`DirectoryRepository`] answers the members directory, conversation modes
//! and a conversation's owner once its creator has gone.
//! A write that must land with its notification takes a [`MessagingTx`] from
//! [`ConversationRepository::begin`] and runs every step on it.

use systemprompt::database::DbPool;
use systemprompt::users::UserRepository;

mod conversations;
mod directory;
mod messages;
mod rows;

pub(crate) use conversations::{ConversationRepository, NewConversation};
pub(crate) use directory::DirectoryRepository;
pub(crate) use messages::{MessageRepository, NewMessage};
pub(crate) use rows::{ConversationRow, MessageRow, UnreadRow};

pub(crate) type MessagingTx = sqlx::Transaction<'static, sqlx::Postgres>;

#[derive(Clone)]
pub(crate) struct MessagingRepositories {
    pub conversations: ConversationRepository,
    pub messages: MessageRepository,
    pub directory: DirectoryRepository,
    pub users: UserRepository,
}

impl MessagingRepositories {
    pub(crate) fn new(db: &DbPool) -> Self {
        Self {
            conversations: ConversationRepository::new(db),
            messages: MessageRepository::new(db),
            directory: DirectoryRepository::new(db),
            users: UserRepository::new(db),
        }
    }
}

pub(crate) const EVENTS_CHANNEL: &str = "msg_events";
