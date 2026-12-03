//! The two halves of an agent reply the responder shares: the transcript
//! lines with each author's name, and the post that lands the reply with its
//! notification and realtime `NOTIFY`.

use systemprompt::identifiers::UserId;
use systemprompt_messaging_wire::AuthorKind;

use super::MessagingService;
use crate::MessagingError;
use crate::ids::{ChatMessageId, ConversationId};
use crate::notify::posted_event;
use crate::repository::{ConversationRepository, MessageRepository, MessageRow, NewMessage};
use crate::rules::{SYSTEM_AUTHOR, author_kind_of};
use crate::turns::Line;

impl MessagingService {
    pub(super) async fn lines(
        &self,
        rows: Vec<MessageRow>,
    ) -> Result<Vec<(ChatMessageId, Line)>, MessagingError> {
        let people: Vec<UserId> = rows
            .iter()
            .filter(|row| author_kind_of(&row.author_kind) == AuthorKind::User)
            .map(|row| UserId::new(row.author_id.as_str()))
            .collect();
        let users = if people.is_empty() {
            Vec::new()
        } else {
            self.users.find_by_ids(&people).await?
        };
        Ok(rows
            .into_iter()
            .filter(|row| row.deleted_at.is_none())
            .map(|row| {
                let author_kind = author_kind_of(&row.author_kind);
                let name = match author_kind {
                    AuthorKind::User => users
                        .iter()
                        .find(|user| user.id.as_str() == row.author_id)
                        .map_or_else(|| row.author_id.clone(), |user| user.name.clone()),
                    AuthorKind::Agent => self
                        .agents
                        .find(&row.author_id, None)
                        .map_or_else(|| row.author_id.clone(), |agent| agent.display_name),
                    AuthorKind::System => SYSTEM_AUTHOR.to_owned(),
                };
                (
                    row.id,
                    Line {
                        author_id: row.author_id,
                        author_kind,
                        name,
                        body: row.body,
                    },
                )
            })
            .collect())
    }

    pub(super) async fn post_reply(
        &self,
        conversation: &ConversationId,
        agent: &str,
        body: &str,
        human: Option<&UserId>,
    ) -> Result<(), MessagingError> {
        let id = ChatMessageId::generate();
        let mut tx = self.conversations.begin().await?;
        MessageRepository::insert_authored_message(
            &mut tx,
            NewMessage {
                id: &id,
                conversation,
                author: agent,
                author_kind: AuthorKind::Agent,
                body,
                card: None,
            },
        )
        .await?;
        if let (Some(sink), Some(human)) = (self.sink.as_ref(), human) {
            let event = posted_event(
                &UserId::new(agent),
                conversation,
                "New direct message".to_owned(),
                body,
                std::slice::from_ref(human),
            )?;
            sink.emit(&mut tx, &event).await?;
        }
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        Ok(())
    }
}
