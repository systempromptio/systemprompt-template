//! Creating conversations.
//!
//! A DM is keyed by its member pair (two sorted user ids, or a user and an
//! agent), so asking for the same pair twice, from either side or from two
//! replicas at once, answers the one conversation. A channel is agent-only only
//! when the request asks for it: public, with a turn budget, its creator
//! steering it without being a member; that is stored and never read off
//! the members, so people joining or leaving never change it. Changing a
//! channel's members is in `roster`.

use systemprompt::identifiers::UserId;
use systemprompt_messaging_wire::system::DEFAULT_TURN_BUDGET;
use systemprompt_messaging_wire::{MemberRef, Visibility};

use super::MessagingService;
use crate::MessagingError;
use crate::ids::{ChatMessageId, ConversationId};
use crate::models::{CHANNEL, ConversationView, CreateConversation, DM, checked_channel_name};
use crate::repository::{ConversationRepository, MessageRepository, NewConversation};
use crate::rules::{agent_dm_key, checked_agent_only, checked_body, dm_key, visibility_str};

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
    agent_only: bool,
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
                agent_only,
            } => {
                let mut people = Vec::new();
                let mut agents = Vec::new();
                for member in members {
                    match member {
                        MemberRef::User(person) => people.push(person),
                        MemberRef::Agent(agent) => {
                            agents.push(self.require_agent(user, &agent).await?);
                        },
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
                        agent_only,
                    },
                )
                .await
            },
        }
    }

    async fn open_dm(
        &self,
        user: &UserId,
        with: MemberRef,
    ) -> Result<ConversationView, MessagingError> {
        let counterpart = match with {
            MemberRef::User(person) => {
                if &person == user {
                    return Err(MessagingError::Invalid(
                        "a direct message needs another person",
                    ));
                }
                self.require_active(std::slice::from_ref(&person)).await?;
                Counterpart::Person(person)
            },
            MemberRef::Agent(agent) => Counterpart::Agent(self.require_agent(user, &agent).await?),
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
                agent_only: false,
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
        let agent_only = checked_agent_only(plan.agent_only, user, &plan.people, &plan.agents)?;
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
                agent_only,
            },
        )
        .await?;
        if created.is_none() {
            tx.rollback().await?;
            return Err(MessagingError::ChannelExists);
        }
        ConversationRepository::set_shape(&mut tx, &id, visibility_str(visibility), turn_budget)
            .await?;
        for person in &people {
            ConversationRepository::insert_member(&mut tx, &id, person).await?;
        }
        for agent in &plan.agents {
            ConversationRepository::insert_agent_member(&mut tx, &id, agent).await?;
        }
        if let Some(opening) = plan.opening.as_deref() {
            let message = ChatMessageId::generate();
            let seq =
                MessageRepository::insert_message(&mut tx, &message, &id, user, opening).await?;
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
}
