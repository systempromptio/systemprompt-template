//! Creating conversations and changing a channel's members.
//!
//! A DM is keyed by its sorted member pair, so asking for the same pair twice,
//! from either side or from two replicas at once, answers the one
//! conversation. A channel is open to its members: any member adds people,
//! a member leaves on their own, and only the creator or an administrator
//! removes someone else. A creator who has left or been purged hands the
//! channel to its earliest remaining member, so someone can always remove.

use systemprompt::identifiers::{JwtToken, UserId};
use systemprompt::users::UserRole;

use super::MessagingService;
use crate::MessagingError;
use crate::ids::ConversationId;
use crate::models::{CHANNEL, ConversationView, CreateConversation, DM, checked_channel_name};
use crate::repository::{ConversationRepository, DirectoryRepository, NewConversation};

impl MessagingService {
    pub(crate) async fn create(
        &self,
        user: &UserId,
        request: CreateConversation,
    ) -> Result<ConversationView, MessagingError> {
        match request {
            CreateConversation::Dm { with } => self.open_dm(user, with).await,
            CreateConversation::Channel { name, members } => {
                self.create_channel(user, &name, members).await
            },
        }
    }

    async fn open_dm(&self, user: &UserId, with: UserId) -> Result<ConversationView, MessagingError> {
        if &with == user {
            return Err(MessagingError::Invalid("a direct message needs another person"));
        }
        self.require_active(std::slice::from_ref(&with)).await?;
        let key = dm_key(user, &with);
        if let Some(existing) = self.conversations.find_dm(&key).await? {
            return self.view_for(&existing, user).await;
        }
        let id = ConversationId::generate();
        let mut tx = self.conversations.begin().await?;
        let created = ConversationRepository::insert_conversation(
            &mut tx,
            NewConversation {
                id: &id,
                kind: DM,
                name: None,
                dm_key: Some(&key),
                created_by: user,
            },
        )
        .await?;
        if created.is_none() {
            tx.rollback().await?;
            let existing = self
                .conversations
                .find_dm(&key)
                .await?
                .ok_or(MessagingError::ConversationNotFound)?;
            return self.view_for(&existing, user).await;
        }
        ConversationRepository::insert_member(&mut tx, &id, user).await?;
        ConversationRepository::insert_member(&mut tx, &id, &with).await?;
        ConversationRepository::notify(&mut tx, &id).await?;
        tx.commit().await?;
        self.view_for(&id, user).await
    }

    async fn create_channel(
        &self,
        user: &UserId,
        name: &str,
        members: Vec<UserId>,
    ) -> Result<ConversationView, MessagingError> {
        let name = checked_channel_name(name)?;
        let mut everyone = members;
        everyone.retain(|member| member != user);
        everyone.sort();
        everyone.dedup();
        self.require_active(&everyone).await?;
        everyone.push(user.clone());
        let id = ConversationId::generate();
        let mut tx = self.conversations.begin().await?;
        let created = ConversationRepository::insert_conversation(
            &mut tx,
            NewConversation {
                id: &id,
                kind: CHANNEL,
                name: Some(&name),
                dm_key: None,
                created_by: user,
            },
        )
        .await?;
        if created.is_none() {
            tx.rollback().await?;
            return Err(MessagingError::ChannelExists);
        }
        for member in &everyone {
            ConversationRepository::insert_member(&mut tx, &id, member).await?;
        }
        ConversationRepository::notify(&mut tx, &id).await?;
        tx.commit().await?;
        self.view_for(&id, user).await
    }

    pub(crate) async fn add_member(
        &self,
        user: &UserId,
        bearer: Option<&JwtToken>,
        conversation: &ConversationId,
        target: &UserId,
    ) -> Result<ConversationView, MessagingError> {
        if self.member_kind(conversation, user).await? != CHANNEL {
            return Err(MessagingError::NotAChannel);
        }
        self.require_active(std::slice::from_ref(target)).await?;
        let documents = self.messages.list_conversation_documents(conversation).await?;
        if !documents.is_empty() {
            let bearer = bearer.ok_or(MessagingError::NoBearer)?;
            for document in &documents {
                self.grants
                    .share_view(bearer, document, std::slice::from_ref(target))
                    .await?;
            }
        }
        let mut tx = self.conversations.begin().await?;
        ConversationRepository::insert_member(&mut tx, conversation, target).await?;
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        self.view_for(conversation, user).await
    }

    pub(crate) async fn remove_member(
        &self,
        user: &UserId,
        conversation: &ConversationId,
        target: &UserId,
    ) -> Result<(), MessagingError> {
        if self.member_kind(conversation, user).await? != CHANNEL {
            return Err(MessagingError::NotAChannel);
        }
        if target != user && !self.may_remove_others(user, conversation).await? {
            return Err(MessagingError::NotCreator);
        }
        let mut tx = self.conversations.begin().await?;
        ConversationRepository::delete_member(&mut tx, conversation, target).await?;
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn may_remove_others(
        &self,
        user: &UserId,
        conversation: &ConversationId,
    ) -> Result<bool, MessagingError> {
        if self.users.is_active_with_role(user, UserRole::Admin.as_str()).await? {
            return Ok(true);
        }
        let mut tx = self.conversations.begin().await?;
        let owner = DirectoryRepository::settle_owner(&mut tx, conversation).await?;
        tx.commit().await?;
        Ok(owner.as_ref() == Some(user))
    }
}

pub fn dm_key(a: &UserId, b: &UserId) -> String {
    let (low, high) = if a.as_str() <= b.as_str() { (a, b) } else { (b, a) };
    format!("{}|{}", low.as_str(), high.as_str())
}
