//! The people behind the user ids: who the caller's conversations are with,
//! what was said last in each, and which account a typed id, username or
//! email address names.

use systemprompt::identifiers::UserId;
use systemprompt_messaging_wire::MemberKind;

use super::{MessagingService, is_active_person};
use crate::MessagingError;
use crate::ids::ConversationId;
use crate::models::{
    ConversationSummary, ConversationView, LastMessage, MemberId, Person, ReadState,
};
use crate::notify::excerpt_of;
use crate::repository::NewestRow;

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
        let with_messages: Vec<String> = views
            .iter()
            .filter(|view| view.last_seq > 0)
            .map(|view| view.id.as_str().to_owned())
            .collect();
        let newest = if with_messages.is_empty() {
            Vec::new()
        } else {
            self.conversations.list_newest(&with_messages).await?
        };
        Ok(views
            .into_iter()
            .map(|conversation| {
                let last_message = newest
                    .iter()
                    .find(|row| row.conversation_id == conversation.id)
                    .map(last_message_of);
                let people = people
                    .iter()
                    .filter(|person| {
                        conversation.members.iter().any(|member| {
                            member.kind == MemberKind::User
                                && member.id.as_str() == person.id.as_str()
                        })
                    })
                    .cloned()
                    .collect();
                ConversationSummary {
                    conversation,
                    people,
                    last_message,
                }
            })
            .collect())
    }

    pub(crate) async fn mark_all_read(
        &self,
        user: &UserId,
        conversation: &ConversationId,
    ) -> Result<ReadState, MessagingError> {
        let view = self.conversation(user, conversation).await?;
        self.mark_read(user, conversation, view.last_seq).await
    }

    pub(crate) async fn resolve_members(
        &self,
        references: &[String],
    ) -> Result<Vec<UserId>, MessagingError> {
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
            .filter(is_active_person)
            .map(|user| user.id)
            .ok_or(MessagingError::Invalid(
                "a member does not name an active person",
            ))
    }
}

fn last_message_of(row: &NewestRow) -> LastMessage {
    LastMessage {
        seq: row.seq,
        author_id: MemberId::new(row.author_id.clone()),
        excerpt: excerpt_of(&row.body),
        deleted: row.deleted_at.is_some(),
        created_at: row.created_at,
    }
}
