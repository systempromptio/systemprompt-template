//! Changing a channel's members. A channel is open to its members: any member
//! adds people, a member leaves on their own, and only the creator removes
//! someone else; agents are added and removed by whoever steers it. Documents
//! shared before a person joined reach them through pending grants.

use systemprompt::identifiers::{JwtToken, UserId};
use systemprompt_messaging_wire::{Access, MemberKind, MemberRef};

use super::MessagingService;
use crate::MessagingError;
use crate::ids::ConversationId;
use crate::models::{CHANNEL, ConversationView};
use crate::repository::ConversationRepository;
use crate::rules::{may_steer, member_kind_str, member_target};

impl MessagingService {
    pub(crate) async fn add_member(
        &self,
        user: &UserId,
        bearer: Option<&JwtToken>,
        conversation: &ConversationId,
        target: MemberRef,
    ) -> Result<ConversationView, MessagingError> {
        let mut tx = match target {
            MemberRef::User(person) => {
                if self.member_kind(conversation, user).await? != CHANNEL {
                    return Err(MessagingError::NotAChannel);
                }
                self.require_active(std::slice::from_ref(&person)).await?;
                let mut tx = self.conversations.begin().await?;
                if ConversationRepository::insert_member(&mut tx, conversation, &person).await? > 0
                {
                    ConversationRepository::insert_pending_grants(&mut tx, conversation, &person)
                        .await?;
                }
                tx
            },
            MemberRef::Agent(agent) => {
                self.require_steward(conversation, user).await?;
                let agent = self.require_agent(user, &agent).await?;
                let mut tx = self.conversations.begin().await?;
                ConversationRepository::insert_agent_member(&mut tx, conversation, &agent).await?;
                tx
            },
        };
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        self.apply_pending_grants(user, bearer, conversation).await;
        self.view_for(conversation, user).await
    }

    pub(crate) async fn join(
        &self,
        user: &UserId,
        bearer: Option<&JwtToken>,
        conversation: &ConversationId,
    ) -> Result<ConversationView, MessagingError> {
        match self.require_access(conversation, user).await? {
            Access::Member => {},
            Access::Reader => {
                self.require_active(std::slice::from_ref(user)).await?;
                let mut tx = self.conversations.begin().await?;
                ConversationRepository::insert_member(&mut tx, conversation, user).await?;
                ConversationRepository::insert_pending_grants(&mut tx, conversation, user).await?;
                ConversationRepository::update_last_read(&mut tx, conversation, user, i64::MAX)
                    .await?;
                ConversationRepository::notify(&mut tx, conversation).await?;
                tx.commit().await?;
            },
        }
        self.apply_pending_grants(user, bearer, conversation).await;
        self.view_for(conversation, user).await
    }

    pub(crate) async fn remove_member(
        &self,
        user: &UserId,
        conversation: &ConversationId,
        segment: &str,
    ) -> Result<(), MessagingError> {
        let (kind, target) = member_target(segment);
        if target.is_empty() {
            return Err(MessagingError::Invalid("name the member to remove"));
        }
        match kind {
            MemberKind::User => {
                if self.member_kind(conversation, user).await? != CHANNEL {
                    return Err(MessagingError::NotAChannel);
                }
                if target != user.as_str() {
                    let head = self
                        .conversations
                        .find_head(conversation)
                        .await?
                        .ok_or(MessagingError::ConversationNotFound)?;
                    if &head.created_by != user {
                        return Err(MessagingError::NotCreator);
                    }
                }
            },
            MemberKind::Agent => self.require_steward(conversation, user).await?,
        }
        let mut tx = self.conversations.begin().await?;
        let removed = ConversationRepository::delete_member(
            &mut tx,
            conversation,
            &target,
            member_kind_str(kind),
        )
        .await?;
        if removed == 0 {
            return Err(MessagingError::MemberNotFound);
        }
        if kind == MemberKind::User {
            ConversationRepository::delete_member_pending_grants(
                &mut tx,
                conversation,
                &UserId::new(target.as_str()),
            )
            .await?;
        }
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        Ok(())
    }

    pub(super) async fn require_steward(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<(), MessagingError> {
        let access = self.require_access(conversation, user).await?;
        let head = self
            .conversations
            .find_head(conversation)
            .await?
            .ok_or(MessagingError::ConversationNotFound)?;
        if head.kind != CHANNEL {
            return Err(MessagingError::NotAChannel);
        }
        let is_creator = &head.created_by == user;
        let is_turn_owner = head.turn_owner.as_ref() == Some(user);
        if may_steer(access == Access::Member, is_creator, is_turn_owner) {
            Ok(())
        } else {
            Err(MessagingError::NotAMember)
        }
    }

    pub(crate) async fn apply_pending_grants(
        &self,
        sharer: &UserId,
        bearer: Option<&JwtToken>,
        conversation: &ConversationId,
    ) {
        let Some(bearer) = bearer else {
            return;
        };
        let pending = match self
            .conversations
            .list_pending_grants(conversation, sharer)
            .await
        {
            Ok(pending) => pending,
            Err(error) => {
                tracing::warn!(conversation = %conversation.as_str(), %error, "pending grants could not be read");
                return;
            },
        };
        for grant in &pending {
            let settled = match self
                .grants
                .share_view(
                    bearer,
                    &grant.document_id,
                    std::slice::from_ref(&grant.member_id),
                )
                .await
            {
                Ok(()) => true,
                Err(MessagingError::GrantRefused { document, status }) => {
                    tracing::warn!(document = %document.as_str(), status, "pending grant refused; dropped");
                    true
                },
                Err(error) => {
                    tracing::warn!(conversation = %conversation.as_str(), %error, "pending grant kept for a later try");
                    false
                },
            };
            if !settled {
                continue;
            }
            if let Err(error) = self
                .conversations
                .delete_pending_grant(conversation, sharer, grant)
                .await
            {
                tracing::warn!(conversation = %conversation.as_str(), %error, "pending grant could not be cleared");
            }
        }
    }
}
