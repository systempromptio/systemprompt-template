//! [`ChannelFeed`]: the messaging member's [`TeamFeed`], through which
//! another member posts a line into a named channel.
//!
//! The channel is created on first use with every active person (read through
//! core's user repository) as a member, and the author joins it if they had
//! left. The post lands with its realtime
//! `NOTIFY` in one transaction and counts as unread for everyone else. It
//! raises no `message.posted` notification: the member that posts through the
//! feed has already notified whoever it concerns.

use async_trait::async_trait;
use sqlx::PgConnection;
use systemprompt::database::DbPool;
use systemprompt::identifiers::UserId;
use systemprompt::users::{AccountKind, UserRepository, UserStatus};
use systemprompt_member_kit::{TeamFeed, TeamFeedError};

use crate::MessagingError;
use crate::ids::{ChatMessageId, ConversationId};
use crate::models::{CHANNEL, checked_body, checked_channel_name};
use crate::repository::{ConversationRepository, MessageRepository, NewConversation};

#[derive(Debug, Clone)]
pub(crate) struct ChannelFeed {
    conversations: ConversationRepository,
    users: UserRepository,
}

impl ChannelFeed {
    pub(crate) fn new(db: &DbPool) -> Self {
        Self {
            conversations: ConversationRepository::new(db),
            users: UserRepository::new(db),
        }
    }

    async fn active_people(&self) -> Result<Vec<UserId>, MessagingError> {
        Ok(self
            .users
            .list_all()
            .await?
            .into_iter()
            .filter(|user| {
                user.status == UserStatus::Active
                    && matches!(user.account_kind, AccountKind::Person)
                    && !user.is_bot
            })
            .map(|user| user.id)
            .collect())
    }

    async fn channel_named(
        &self,
        conn: &mut PgConnection,
        name: &str,
        author: &UserId,
    ) -> Result<ConversationId, MessagingError> {
        if let Some(existing) = ConversationRepository::find_channel(&mut *conn, name).await? {
            return Ok(existing);
        }
        let id = ConversationId::generate();
        ConversationRepository::insert_conversation(
            &mut *conn,
            NewConversation {
                id: &id,
                kind: CHANNEL,
                name: Some(name),
                dm_key: None,
                created_by: author,
            },
        )
        .await?
        .ok_or(MessagingError::ChannelExists)?;
        for person in self.active_people().await? {
            ConversationRepository::insert_member(&mut *conn, &id, &person).await?;
        }
        Ok(id)
    }

    async fn post_line(
        &self,
        channel: &str,
        author: &UserId,
        body: &str,
    ) -> Result<(), MessagingError> {
        let name = checked_channel_name(channel)?;
        let body = checked_body(body)?;
        let mut tx = self.conversations.begin().await?;
        let conversation = self.channel_named(&mut tx, &name, author).await?;
        ConversationRepository::insert_member(&mut tx, &conversation, author).await?;
        let id = ChatMessageId::generate();
        let seq =
            MessageRepository::insert_message(&mut tx, &id, &conversation, author, &body).await?;
        ConversationRepository::update_last_read(&mut tx, &conversation, author, seq).await?;
        ConversationRepository::notify(&mut tx, &conversation).await?;
        tx.commit().await?;
        Ok(())
    }
}

#[async_trait]
impl TeamFeed for ChannelFeed {
    async fn post(&self, channel: &str, author: &UserId, body: &str) -> Result<(), TeamFeedError> {
        self.post_line(channel, author, body)
            .await
            .map_err(TeamFeedError::new)
    }
}
