//! Posting, editing, deleting, paging and read state of messages.
//!
//! A post allocates the conversation's next `seq`, writes the message (with
//! how it was posted, decided by the caller from the request's actor) and its
//! attachments, appends one `message.posted` event for its recipients to the
//! notifications outbox and sends the realtime `NOTIFY`, all in one
//! transaction. Attached documents are shared with the other members first,
//! so a message never names a document its readers cannot open.

use systemprompt::identifiers::{DocumentId, JwtToken, UserId};

use super::MessagingService;
use crate::MessagingError;
use crate::authorship::PostedBy;
use crate::ids::{ChatMessageId, ConversationId};
use crate::models::{
    DEFAULT_PAGE, DM, HistoryQuery, MAX_PAGE, MessagePage, MessageView, PostMessage, ReadState, checked_body,
    mentioned_names,
};
use crate::notify::posted_event;
use crate::repository::{ConversationRepository, MessageRepository, NewMessage};

const MAX_ATTACHMENTS: usize = 10;

#[derive(Debug, Clone)]
pub(crate) struct Author<'a> {
    pub user: &'a UserId,
    pub posted_by: PostedBy,
    pub bearer: Option<&'a JwtToken>,
}

impl MessagingService {
    pub(crate) async fn history(
        &self,
        user: &UserId,
        conversation: &ConversationId,
        query: HistoryQuery,
    ) -> Result<MessagePage, MessagingError> {
        self.member_kind(conversation, user).await?;
        let limit = query.limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
        let rows = self
            .messages
            .list_page(conversation, query.before_seq, query.after_seq, limit)
            .await?;
        Ok(MessagePage {
            messages: rows.into_iter().map(MessageView::from).collect(),
        })
    }

    pub(crate) async fn post(
        &self,
        author: Author<'_>,
        conversation: &ConversationId,
        message: &PostMessage,
    ) -> Result<MessageView, MessagingError> {
        let Author {
            user,
            posted_by,
            bearer,
        } = author;
        let kind = self.member_kind(conversation, user).await?;
        let body = checked_body(&message.body)?;
        let documents = parse_documents(&message.attachments)?;
        let others: Vec<UserId> = self
            .conversations
            .list_member_ids(conversation)
            .await?
            .into_iter()
            .filter(|member| member != user)
            .collect();
        if !documents.is_empty() && !others.is_empty() {
            let bearer = bearer.ok_or(MessagingError::NoBearer)?;
            for document in &documents {
                self.grants.share_view(bearer, document, &others).await?;
            }
        }
        let recipients = if kind == DM {
            others
        } else {
            self.mentioned(conversation, user, &body).await?
        };
        let id = ChatMessageId::generate();
        let mut tx = self.conversations.begin().await?;
        let seq = MessageRepository::insert_message(
            &mut tx,
            NewMessage {
                id: &id,
                conversation,
                author: user,
                posted_by: &posted_by,
                body: &body,
            },
        )
        .await?;
        for document in &documents {
            MessageRepository::insert_attachment(&mut tx, &id, document).await?;
        }
        if let Some(sink) = self.sink.as_ref().filter(|_| !recipients.is_empty()) {
            let title = if kind == DM { "New direct message" } else { "You were mentioned" };
            let event = posted_event(user, conversation, title.to_owned(), &body, &recipients)?;
            sink.emit(&mut tx, &event).await?;
        }
        ConversationRepository::update_last_read(&mut tx, conversation, user, seq).await?;
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        self.message(conversation, &id).await
    }

    pub(crate) async fn edit(
        &self,
        user: &UserId,
        conversation: &ConversationId,
        message: &ChatMessageId,
        body: &str,
    ) -> Result<MessageView, MessagingError> {
        self.member_kind(conversation, user).await?;
        let body = checked_body(body)?;
        let mut tx = self.conversations.begin().await?;
        let changed =
            MessageRepository::update_body(&mut tx, conversation, message, user, &body).await?;
        if changed == 0 {
            tx.rollback().await?;
            return Err(self.why_unchanged(conversation, message).await);
        }
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        self.message(conversation, message).await
    }

    pub(crate) async fn delete(
        &self,
        user: &UserId,
        conversation: &ConversationId,
        message: &ChatMessageId,
    ) -> Result<(), MessagingError> {
        self.member_kind(conversation, user).await?;
        let mut tx = self.conversations.begin().await?;
        let changed =
            MessageRepository::delete_message(&mut tx, conversation, message, user).await?;
        if changed == 0 {
            tx.rollback().await?;
            return Err(self.why_unchanged(conversation, message).await);
        }
        ConversationRepository::notify(&mut tx, conversation).await?;
        tx.commit().await?;
        Ok(())
    }

    pub(crate) async fn mark_read(
        &self,
        user: &UserId,
        conversation: &ConversationId,
        seq: i64,
    ) -> Result<ReadState, MessagingError> {
        let mut tx = self.conversations.begin().await?;
        let last_read_seq = ConversationRepository::update_last_read(&mut tx, conversation, user, seq)
            .await?
            .ok_or(MessagingError::ConversationNotFound)?;
        tx.commit().await?;
        self.touch(conversation).await?;
        Ok(ReadState { last_read_seq })
    }

    async fn message(
        &self,
        conversation: &ConversationId,
        message: &ChatMessageId,
    ) -> Result<MessageView, MessagingError> {
        self.messages
            .find_message(conversation, message)
            .await?
            .map(MessageView::from)
            .ok_or(MessagingError::MessageNotFound)
    }

    async fn why_unchanged(
        &self,
        conversation: &ConversationId,
        message: &ChatMessageId,
    ) -> MessagingError {
        match self.messages.find_message(conversation, message).await {
            Ok(Some(row)) if row.deleted_at.is_none() => MessagingError::NotAuthor,
            Ok(_) => MessagingError::MessageNotFound,
            Err(error) => MessagingError::Database(error),
        }
    }

    async fn mentioned(
        &self,
        conversation: &ConversationId,
        author: &UserId,
        body: &str,
    ) -> Result<Vec<UserId>, MessagingError> {
        let names = mentioned_names(body);
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let members = self.conversations.list_member_ids(conversation).await?;
        let mut users: Vec<UserId> = self
            .users
            .find_by_ids(&members)
            .await?
            .into_iter()
            .filter(|user| names.contains(&user.name.to_lowercase()))
            .map(|user| user.id)
            .collect();
        users.retain(|candidate| candidate != author);
        users.sort();
        users.dedup();
        Ok(users)
    }
}

fn parse_documents(raw: &[String]) -> Result<Vec<DocumentId>, MessagingError> {
    if raw.len() > MAX_ATTACHMENTS {
        return Err(MessagingError::Invalid("a message carries at most 10 attachments"));
    }
    let mut documents = raw
        .iter()
        .map(|id| DocumentId::try_new(id.as_str()))
        .collect::<Result<Vec<_>, _>>()?;
    documents.sort();
    documents.dedup();
    Ok(documents)
}
