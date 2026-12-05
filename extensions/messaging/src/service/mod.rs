//! What a signed-in member may do to the conversations they can reach.
//!
//! Every call names the caller. A conversation is reached through the
//! caller's membership, or read without it when it is a public channel or an
//! agent-only conversation; anything else answers `conversation_not_found`,
//! never `forbidden`. A write commits with its realtime `NOTIFY` in one
//! transaction, so a stream wakes only for what landed.

mod directory;
mod members;
mod mentions;
mod people;
mod posting;
#[cfg(feature = "agent-replies")]
mod reply;
#[cfg(feature = "agent-replies")]
mod responder;
mod roster;
#[cfg(not(feature = "agent-replies"))]
mod unavailable;

#[cfg(feature = "agent-replies")]
pub(crate) use responder::AgentReplies;

use systemprompt::extension::DynNotificationSink;
use systemprompt::identifiers::UserId;
use systemprompt::models::auth::Permission;
use systemprompt::users::{AccountKind, User, UserRepository, UserStatus};
use systemprompt_messaging_wire::{Access, ConversationKind};

use crate::MessagingError;
use crate::agents::AgentDirectory;
use crate::grants::DocumentGrants;
use crate::ids::ConversationId;
use crate::models::{ConversationList, ConversationView, UnreadCounts, UnreadEntry};
use crate::realtime::MessagingNotifier;
use crate::repository::{ConversationRepository, MessageRepository};
use crate::rules::{access, caller_permissions, visibility_of};

#[derive(Clone)]
pub(crate) struct MessagingService {
    conversations: ConversationRepository,
    messages: MessageRepository,
    users: UserRepository,
    sink: Option<DynNotificationSink>,
    grants: DocumentGrants,
    agents: AgentDirectory,
    notifier: MessagingNotifier,
    #[cfg(feature = "agent-replies")]
    replies: Option<AgentReplies>,
}

impl std::fmt::Debug for MessagingService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessagingService")
            .field("notifications", &self.sink.is_some())
            .finish_non_exhaustive()
    }
}

impl MessagingService {
    #[expect(
        clippy::too_many_arguments,
        reason = "one parameter per collaborator the extension's composition root injects"
    )]
    pub(crate) fn new(
        conversations: ConversationRepository,
        messages: MessageRepository,
        users: UserRepository,
        sink: Option<DynNotificationSink>,
        grants: DocumentGrants,
        agents: AgentDirectory,
        notifier: MessagingNotifier,
    ) -> Self {
        Self {
            conversations,
            messages,
            users,
            sink: sink.filter(|sink| sink.is_available()),
            grants,
            agents,
            notifier,
            #[cfg(feature = "agent-replies")]
            replies: None,
        }
    }

    #[cfg(feature = "agent-replies")]
    pub(crate) fn with_agent_replies(mut self, replies: AgentReplies) -> Self {
        self.replies = Some(replies);
        self
    }

    pub(crate) const fn notifier(&self) -> &MessagingNotifier {
        &self.notifier
    }

    pub(crate) async fn find_access(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<Option<Access>, MessagingError> {
        let Some(facts) = self
            .conversations
            .find_access_facts(conversation, user)
            .await?
        else {
            return Ok(None);
        };
        Ok(access(
            facts.is_member,
            ConversationKind::from_stored(&facts.kind),
            visibility_of(&facts.visibility),
            facts.agent_only,
        ))
    }

    pub(crate) async fn can_read(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<bool, MessagingError> {
        Ok(self.find_access(conversation, user).await?.is_some())
    }

    pub(crate) async fn list(&self, user: &UserId) -> Result<ConversationList, MessagingError> {
        let rows = self.conversations.list_for_user(user).await?;
        Ok(ConversationList {
            conversations: rows.into_iter().map(ConversationView::from).collect(),
        })
    }

    pub(crate) async fn unread(&self, user: &UserId) -> Result<UnreadCounts, MessagingError> {
        let conversations: Vec<UnreadEntry> = self
            .conversations
            .list_unread(user)
            .await?
            .into_iter()
            .map(|row| UnreadEntry {
                conversation_id: row.conversation_id,
                unread: row.unread,
            })
            .collect();
        Ok(UnreadCounts {
            total: conversations.iter().map(|entry| entry.unread).sum(),
            conversations,
        })
    }

    async fn member_kind(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<String, MessagingError> {
        if let Some(kind) = self
            .conversations
            .find_kind_if_member(conversation, user)
            .await?
        {
            return Ok(kind);
        }
        if self.can_read(conversation, user).await? {
            Err(MessagingError::NotAMember)
        } else {
            Err(MessagingError::ConversationNotFound)
        }
    }

    async fn require_access(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<Access, MessagingError> {
        self.find_access(conversation, user)
            .await?
            .ok_or(MessagingError::ConversationNotFound)
    }

    pub(crate) async fn conversation(
        &self,
        user: &UserId,
        conversation: &ConversationId,
    ) -> Result<ConversationView, MessagingError> {
        self.view_for(conversation, user).await
    }

    async fn view_for(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<ConversationView, MessagingError> {
        self.require_access(conversation, user).await?;
        self.conversations
            .find_view(conversation, user)
            .await?
            .map(ConversationView::from)
            .ok_or(MessagingError::ConversationNotFound)
    }

    async fn require_active(&self, users: &[UserId]) -> Result<(), MessagingError> {
        if users.is_empty() {
            return Ok(());
        }
        let found = self
            .users
            .find_by_ids(users)
            .await?
            .into_iter()
            .filter(is_active_person)
            .count();
        if found == users.len() {
            Ok(())
        } else {
            Err(MessagingError::Invalid(
                "every member must be an active person",
            ))
        }
    }

    async fn held_permissions(&self, user: &UserId) -> Result<Vec<Permission>, MessagingError> {
        let roles = self
            .users
            .find_by_id(user)
            .await?
            .map(|found| found.roles)
            .unwrap_or_default();
        Ok(caller_permissions(&roles))
    }

    async fn require_agent(&self, user: &UserId, name: &str) -> Result<String, MessagingError> {
        let held = self.held_permissions(user).await?;
        self.agents
            .find(name, Some(&held))
            .map(|agent| agent.name)
            .ok_or_else(|| MessagingError::UnknownAgent(name.trim().to_owned()))
    }
}

pub(crate) fn is_active_person(user: &User) -> bool {
    user.status == UserStatus::Active
        && matches!(user.account_kind, AccountKind::Person)
        && !user.is_bot
}
