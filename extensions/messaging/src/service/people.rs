//! The people behind the user ids: who the caller's conversations are with,
//! what was said last in each, and which account a typed id, username or
//! email address names.

use futures_util::future::try_join_all;
use systemprompt::identifiers::UserId;
use systemprompt::users::UserStatus;
use systemprompt_messaging_wire::MemberKind;

use super::MessagingService;
use crate::MessagingError;
use crate::ids::ConversationId;
use crate::models::{
    ConversationSummary, ConversationView, HistoryQuery, LastMessage, MessageView, Person, ReadState,
};
use crate::notify::excerpt_of;

impl MessagingService {
    pub(crate) async fn require_caller(&self, user: &UserId) -> Result<(), MessagingError> {
        self.require_active(std::slice::from_ref(user)).await
    }

    pub(crate) async fn list_people(&self, ids: &[UserId]) -> Result<Vec<Person>, MessagingError> {
        let mut people: Vec<Person> = self
            .users
            .find_by_ids(ids)
            .await?
            .into_iter()
            .map(|user| Person {
                id: user.id,
                username: user.name,
                display_name: user.display_name,
            })
            .collect();
        people.sort_by(|a, b| a.username.cmp(&b.username));
        Ok(people)
    }

    pub(crate) async fn list_summaries(
        &self,
        user: &UserId,
        unread_only: bool,
    ) -> Result<Vec<ConversationSummary>, MessagingError> {
        let views: Vec<ConversationView> = self
            .list(user)
            .await?
            .conversations
            .into_iter()
            .filter(|view| !unread_only || view.unread > 0)
            .collect();
        let mut ids: Vec<UserId> = views
            .iter()
            .flat_map(|view| view.members.iter())
            .filter(|member| member.kind == MemberKind::User)
            .map(|member| UserId::new(member.id.as_str()))
            .collect();
        ids.sort();
        ids.dedup();
        let people = self.list_people(&ids).await?;
        try_join_all(views.into_iter().map(|view| self.summary(user, view, &people))).await
    }

    async fn summary(
        &self,
        user: &UserId,
        conversation: ConversationView,
        everyone: &[Person],
    ) -> Result<ConversationSummary, MessagingError> {
        let last_message = if conversation.last_seq > 0 {
            let newest = HistoryQuery {
                limit: Some(1),
                ..HistoryQuery::default()
            };
            self.history(user, &conversation.id, newest)
                .await?
                .messages
                .pop()
                .map(last_message_of)
        } else {
            None
        };
        let people = everyone
            .iter()
            .filter(|person| {
                conversation.members.iter().any(|member| {
                    member.kind == MemberKind::User && member.id.as_str() == person.id.as_str()
                })
            })
            .cloned()
            .collect();
        Ok(ConversationSummary {
            conversation,
            people,
            last_message,
        })
    }

    pub(crate) async fn mark_all_read(
        &self,
        user: &UserId,
        conversation: &ConversationId,
    ) -> Result<ReadState, MessagingError> {
        let view = self.conversation(user, conversation).await?;
        self.mark_read(user, conversation, view.last_seq).await
    }

    pub(crate) async fn resolve_members(&self, references: &[String]) -> Result<Vec<UserId>, MessagingError> {
        let mut members = Vec::with_capacity(references.len());
        for reference in references {
            members.push(self.member_named(reference).await?);
        }
        members.sort();
        members.dedup();
        Ok(members)
    }

    async fn member_named(&self, reference: &str) -> Result<UserId, MessagingError> {
        let handle = reference.trim().trim_start_matches('@');
        let found = if handle.contains('@') {
            self.users.find_by_email(handle).await?
        } else {
            match self.users.find_by_id(&UserId::new(handle)).await? {
                Some(user) => Some(user),
                None => self.users.find_by_name(handle).await?,
            }
        };
        found
            .filter(|user| user.status == UserStatus::Active)
            .map(|user| user.id)
            .ok_or_else(|| MessagingError::UnknownMember(reference.trim().to_owned()))
    }
}

fn last_message_of(message: MessageView) -> LastMessage {
    LastMessage {
        seq: message.seq,
        author_id: message.author_id,
        excerpt: excerpt_of(&message.body),
        deleted: message.deleted_at.is_some(),
        created_at: message.created_at,
    }
}
