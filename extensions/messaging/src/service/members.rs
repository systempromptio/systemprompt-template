//! Creating conversations and changing a channel's members.
//!
//! A DM is keyed by its member pair (two sorted user ids, or a user and an
//! agent), so asking for the same pair twice, from either side or from two
//! replicas at once, answers the one conversation. A channel is open to its
//! members: any member adds people or agents, a member leaves on their own,
//! and only the creator removes someone else. A channel created with agents
//! and no other people is agent-only: public, with a turn budget, and its
//! creator reads it without being a member.

use systemprompt::identifiers::{JwtToken, UserId};
use systemprompt_messaging_wire::system::DEFAULT_TURN_BUDGET;
use systemprompt_messaging_wire::{Access, MemberRef, Visibility};

use super::MessagingService;
use crate::MessagingError;
use crate::ids::{ChatMessageId, ConversationId};
use crate::models::{CHANNEL, ConversationView, CreateConversation, DM, checked_channel_name};
use crate::repository::{ConversationRepository, MessageRepository, NewConversation};
use crate::rules::{agent_dm_key, checked_body, dm_key, is_agent_only, visibility_str};

enum Counterpart {
    Person(UserId),
    Agent(String),
}

struct ChannelPlan {
    name: String,
    visibility: Visibility,
    people: Vec<UserId>,
    agents: Vec<String>,
    opening: Option<String>,
}

impl MessagingService {
    pub(crate) async fn create(
        &self,
        user: &UserId,
        request: CreateConversation,
    ) -> Result<ConversationView, MessagingError> {
        match request {
            CreateConversation::Dm { with } => self.open_dm(user, with).await,
            CreateConversation::Channel {
                name,
                visibility,
                members,
                opening,
            } => {
                let mut people = Vec::new();
                let mut agents = Vec::new();
                for member in members {
                    match member {
                        MemberRef::User(person) => people.push(person),
                        MemberRef::Agent(agent) => agents.push(self.require_agent(&agent)?),
                    }
                }
                agents.sort();
                agents.dedup();
                let opening = opening
                    .filter(|text| !text.trim().is_empty())
                    .map(|text| checked_body(&text))
                    .transpose()?;
                self.create_channel(
                    user,
                    ChannelPlan {
                        name,
                        visibility,
                        people,
                        agents,
                        opening,
                    },
                )
                .await
            },
        }
    }

    async fn open_dm(&self, user: &UserId, with: MemberRef) -> Result<ConversationView, MessagingError> {
        let counterpart = match with {
            MemberRef::User(person) => {
                if &person == user {
                    return Err(MessagingError::Invalid("a direct message needs another person"));
                }
                self.require_active(std::slice::from_ref(&person)).await?;
                Counterpart::Person(person)
            },
            MemberRef::Agent(agent) => Counterpart::Agent(self.require_agent(&agent)?),
        };
        let key = match &counterpart {
            Counterpart::Person(person) => dm_key(user, person),
            Counterpart::Agent(agent) => agent_dm_key(user, agent),
        };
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
        match &counterpart {
            Counterpart::Person(person) => {
                ConversationRepository::insert_member(&mut tx, &id, person).await?;
            },
            Counterpart::Agent(agent) => {
                ConversationRepository::insert_agent_member(&mut tx, &id, agent).await?;
            },
        }
        ConversationRepository::notify(&mut tx, &id).await?;
        tx.commit().await?;
        self.view_for(&id, user).await
    }

    async fn create_channel(
        &self,
        user: &UserId,
        plan: ChannelPlan,
    ) -> Result<ConversationView, MessagingError> {
        let name = checked_channel_name(&plan.name)?;
        let agent_only = is_agent_only(user, &plan.people, &plan.agents);
        let mut people = plan.people;
        if agent_only {
            people.clear();
        } else {
            people.push(user.clone());
        }
        people.sort();
        people.dedup();
        self.require_active(&people).await?;
        let (visibility, turn_budget) = if agent_only {
            (Visibility::Public, DEFAULT_TURN_BUDGET)
        } else {
            (plan.visibility, 0)
        };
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
        ConversationRepository::set_shape(&mut tx, &id, visibility_str(visibility), turn_budget).await?;
        for person in &people {
            ConversationRepository::insert_member(&mut tx, &id, person).await?;
        }
        for agent in &plan.agents {
            ConversationRepository::insert_agent_member(&mut tx, &id, agent).await?;
        }
        if let Some(opening) = plan.opening.as_deref() {
            let message = ChatMessageId::generate();
            let seq = MessageRepository::insert_message(&mut tx, &message, &id, user, opening).await?;
            ConversationRepository::update_last_read(&mut tx, &id, user, seq).await?;
        }
        ConversationRepository::notify(&mut tx, &id).await?;
        tx.commit().await?;
        #[cfg(feature = "agent-replies")]
        if plan.opening.is_some() && !plan.agents.is_empty() {
            self.respond_after(&id, None);
        }
        self.view_for(&id, user).await
    }

    pub(crate) async fn add_member(
        &self,
        user: &UserId,
        bearer: Option<&JwtToken>,
        conversation: &ConversationId,
        target: MemberRef,
    ) -> Result<ConversationView, MessagingError> {
        if self.member_kind(conversation, user).await? != CHANNEL {
            return Err(MessagingError::NotAChannel);
        }
        let mut tx = match target {
            MemberRef::User(person) => {
                self.require_active(std::slice::from_ref(&person)).await?;
                self.share_history(bearer, conversation, &person).await?;
                let mut tx = self.conversations.begin().await?;
                ConversationRepository::insert_member(&mut tx, conversation, &person).await?;
                tx
            },
            MemberRef::Agent(agent) => {
                let agent = self.require_agent(&agent)?;
                let mut tx = self.conversations.begin().await?;
                ConversationRepository::insert_agent_member(&mut tx, conversation, &agent).await?;
                tx
            },
        };
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        self.view_for(conversation, user).await
    }

    async fn share_history(
        &self,
        bearer: Option<&JwtToken>,
        conversation: &ConversationId,
        person: &UserId,
    ) -> Result<(), MessagingError> {
        let documents = self.messages.list_conversation_documents(conversation).await?;
        if documents.is_empty() {
            return Ok(());
        }
        let bearer = bearer.ok_or(MessagingError::NoBearer)?;
        for document in &documents {
            self.grants
                .share_view(bearer, document, std::slice::from_ref(person))
                .await?;
        }
        Ok(())
    }

    pub(crate) async fn join(
        &self,
        user: &UserId,
        conversation: &ConversationId,
    ) -> Result<ConversationView, MessagingError> {
        match self.require_access(conversation, user).await? {
            Access::Member => {},
            Access::Reader => {
                self.require_active(std::slice::from_ref(user)).await?;
                let mut tx = self.conversations.begin().await?;
                ConversationRepository::insert_member(&mut tx, conversation, user).await?;
                ConversationRepository::update_last_read(&mut tx, conversation, user, i64::MAX).await?;
                ConversationRepository::notify(&mut tx, conversation).await?;
                tx.commit().await?;
            },
        }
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
        if target != user {
            let head = self
                .conversations
                .find_head(conversation)
                .await?
                .ok_or(MessagingError::ConversationNotFound)?;
            if &head.created_by != user {
                return Err(MessagingError::NotCreator);
            }
        }
        let mut tx = self.conversations.begin().await?;
        ConversationRepository::delete_member(&mut tx, conversation, target.as_str()).await?;
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        Ok(())
    }
}
