//! What a signed-in member may do to the conversations they belong to.
//!
//! Every call names the caller, and every conversation is reached through the
//! caller's membership: a conversation the caller is not in answers
//! `conversation_not_found`, never `forbidden`. A write commits with its
//! realtime `NOTIFY` in one transaction, so a stream wakes only for what
//! landed.

mod directory;
mod members;
mod people;
mod posting;

pub use members::dm_key;
pub(crate) use posting::Author;

use systemprompt::extension::DynNotificationSink;
use systemprompt::identifiers::UserId;
use systemprompt::users::UserRepository;

use crate::MessagingError;
use crate::directory::messageable;
use crate::grants::DocumentGrants;
use crate::ids::ConversationId;
use crate::models::{ConversationList, ConversationView, UnreadCounts, UnreadEntry};
use crate::realtime::MessagingNotifier;
use crate::repository::{
    ConversationRepository, DirectoryRepository, MessageRepository, MessagingRepositories,
};

#[derive(Clone)]
pub(crate) struct MessagingService {
    conversations: ConversationRepository,
    messages: MessageRepository,
    directory: DirectoryRepository,
    users: UserRepository,
    sink: Option<DynNotificationSink>,
    grants: DocumentGrants,
    notifier: MessagingNotifier,
}

impl std::fmt::Debug for MessagingService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessagingService")
            .field("notifications", &self.sink.is_some())
            .finish_non_exhaustive()
    }
}

impl MessagingService {
    pub(crate) fn new(
        repositories: MessagingRepositories,
        sink: Option<DynNotificationSink>,
        grants: DocumentGrants,
        notifier: MessagingNotifier,
    ) -> Self {
        let MessagingRepositories {
            conversations,
            messages,
            directory,
            users,
        } = repositories;
        Self {
            conversations,
            messages,
            directory,
            users,
            sink: sink.filter(|sink| sink.is_available()),
            grants,
            notifier,
        }
    }

    pub(crate) const fn notifier(&self) -> &MessagingNotifier {
        &self.notifier
    }

    pub(crate) async fn is_member(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<bool, MessagingError> {
        Ok(self
            .conversations
            .find_kind_if_member(conversation, user)
            .await?
            .is_some())
    }

    pub(crate) async fn list(&self, user: &UserId) -> Result<ConversationList, MessagingError> {
        let rows = self.conversations.list_for_user(user).await?;
        let views = rows.into_iter().map(ConversationView::from).collect();
        Ok(ConversationList {
            conversations: self.with_modes(views).await?,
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
        self.conversations
            .find_kind_if_member(conversation, user)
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
        let view = self
            .conversations
            .find_member_view(conversation, user)
            .await?
            .map(ConversationView::from)
            .ok_or(MessagingError::ConversationNotFound)?;
        let mut views = self.with_modes(vec![view]).await?;
        views.pop().ok_or(MessagingError::ConversationNotFound)
    }

    async fn touch(&self, conversation: &ConversationId) -> Result<(), MessagingError> {
        let mut tx = self.conversations.begin().await?;
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn require_active(&self, users: &[UserId]) -> Result<(), MessagingError> {
        let found = self
            .users
            .find_by_ids(users)
            .await?
            .into_iter()
            .filter(messageable)
            .count();
        if found == users.len() {
            Ok(())
        } else {
            Err(MessagingError::Invalid(
                "every member must be an active person; service accounts cannot be messaged",
            ))
        }
    }
}
