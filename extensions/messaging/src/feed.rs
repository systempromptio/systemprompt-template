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
use systemprompt::identifiers::UserId;
use systemprompt::users::UserRepository;
use systemprompt_member_kit::{TeamFeed, TeamFeedError};

use crate::MessagingError;
use crate::ids::{ChatMessageId, ConversationId};
use crate::models::{CHANNEL, checked_body, checked_channel_name};
use crate::repository::{ConversationRepository, MessageRepository, NewConversation};
use crate::service::is_active_person;

#[derive(Debug, Clone)]
pub(crate) struct ChannelFeed {
    conversations: ConversationRepository,
    users: UserRepository,
}

impl ChannelFeed {
    pub(crate) const fn new(conversations: ConversationRepository, users: UserRepository) -> Self {
        Self {
            conversations,
            users,
        }
    }

    async fn active_people(&self) -> Result<Vec<UserId>, MessagingError> {
        let active = self.users.list_active_ids(i64::MAX).await?;
        Ok(self
            .users
            .find_by_ids(&active)
            .await?
            .into_iter()
            .filter(is_active_person)
            .map(|user| user.id)
            .collect())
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
        let conversation =
            if let Some(existing) = ConversationRepository::find_channel(&mut tx, &name).await? {
                existing
            } else {
                let id = ConversationId::generate();
                ConversationRepository::insert_conversation(
                    &mut tx,
                    NewConversation {
                        id: &id,
                        kind: CHANNEL,
                        name: Some(&name),
                        dm_key: None,
                        created_by: author,
                        agent_only: false,
                    },
                )
                .await?
                .ok_or(MessagingError::ChannelExists)?;
                for person in self.active_people().await? {
                    ConversationRepository::insert_member(&mut tx, &id, &person).await?;
                }
                id
            };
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
