//! Posting, editing, deleting, paging and read state of messages.
//!
//! A post allocates the conversation's next `seq`, writes the message and its
//! attachments, appends one `message.posted` event for its recipients to the
//! notifications outbox and sends the realtime `NOTIFY`, all in one
//! transaction. Attached documents are shared with the other members first,
//! so a message never names a document its readers cannot open.

use systemprompt::identifiers::{DocumentId, JwtToken, UserId};
#[cfg(not(feature = "agent-replies"))]
use systemprompt_messaging_wire::system::AGENT_UNAVAILABLE;
use systemprompt_messaging_wire::{AuthorKind, CardKind, MemberKind};

use super::MessagingService;
use crate::MessagingError;
use crate::ids::{ChatMessageId, ConversationId};
use crate::models::{
    DEFAULT_PAGE, DM, HistoryQuery, MAX_PAGE, MessagePage, MessageView, PostMessage, ReadState, checked_body,
    mentioned_names,
};
use crate::notify::posted_event;
use crate::repository::{ConversationRepository, MemberRow, MessageRepository, NewMessage};
use crate::rules::{SYSTEM_AUTHOR, checked_card, post_body};

struct Mentions {
    people: Vec<UserId>,
    agents: Vec<String>,
}

const MAX_ATTACHMENTS: usize = 10;

impl MessagingService {
    pub(crate) async fn history(
        &self,
        user: &UserId,
        conversation: &ConversationId,
        query: HistoryQuery,
    ) -> Result<MessagePage, MessagingError> {
        self.require_access(conversation, user).await?;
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
        user: &UserId,
        bearer: Option<&JwtToken>,
        conversation: &ConversationId,
        message: &PostMessage,
    ) -> Result<MessageView, MessagingError> {
        let kind = self.member_kind(conversation, user).await?;
        let card = checked_card(message.card.as_ref())?;
        let body = post_body(&message.body, card.as_ref())?;
        let attachments = parse_documents(&message.attachments)?;
        let mut documents = attachments.clone();
        if let Some(card) = card.as_ref().filter(|card| card.kind == CardKind::Document) {
            documents.push(DocumentId::try_new(card.id.as_str())?);
            documents.sort();
            documents.dedup();
        }
        let members = self.conversations.list_members(conversation).await?;
        let others: Vec<UserId> = members
            .iter()
            .filter(|member| member.kind() == MemberKind::User && member.id != user.as_str())
            .map(|member| UserId::new(member.id.as_str()))
            .collect();
        if !documents.is_empty() && !others.is_empty() {
            let bearer = bearer.ok_or(MessagingError::NoBearer)?;
            for document in &documents {
                self.grants.share_view(bearer, document, &others).await?;
            }
        }
        let (recipients, addressed_agents) = if kind == DM {
            let agents = members
                .iter()
                .filter(|member| member.kind() == MemberKind::Agent)
                .map(|member| member.id.clone())
                .collect::<Vec<_>>();
            (others, agents)
        } else {
            let mentions = self.mentioned(&members, user, &body).await?;
            (mentions.people, mentions.agents)
        };
        let id = ChatMessageId::generate();
        let mut tx = self.conversations.begin().await?;
        let seq = MessageRepository::insert_authored_message(
            &mut tx,
            NewMessage {
                id: &id,
                conversation,
                author: user.as_str(),
                author_kind: AuthorKind::User,
                body: &body,
                card: card.as_ref(),
            },
        )
        .await?;
        for document in &attachments {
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
        #[cfg(not(feature = "agent-replies"))]
        if !addressed_agents.is_empty() {
            self.post_system(conversation, AGENT_UNAVAILABLE).await?;
        }
        #[cfg(feature = "agent-replies")]
        if !addressed_agents.is_empty() {
            self.respond_after(conversation, Some(id.clone()));
        }
        self.message(conversation, &id).await
    }

    pub(crate) async fn post_system(
        &self,
        conversation: &ConversationId,
        body: &str,
    ) -> Result<MessageView, MessagingError> {
        let id = ChatMessageId::generate();
        let mut tx = self.conversations.begin().await?;
        MessageRepository::insert_authored_message(
            &mut tx,
            NewMessage {
                id: &id,
                conversation,
                author: SYSTEM_AUTHOR,
                author_kind: AuthorKind::System,
                body,
                card: None,
            },
        )
        .await?;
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
        members: &[MemberRow],
        author: &UserId,
        body: &str,
    ) -> Result<Mentions, MessagingError> {
        let names = mentioned_names(body);
        if names.is_empty() {
            return Ok(Mentions {
                people: Vec::new(),
                agents: Vec::new(),
            });
        }
        let member_people: Vec<UserId> = members
            .iter()
            .filter(|member| member.kind() == MemberKind::User)
            .map(|member| UserId::new(member.id.as_str()))
            .collect();
        let mut people: Vec<UserId> = self
            .users
            .find_by_ids(&member_people)
            .await?
            .into_iter()
            .filter(|user| names.contains(&user.name.to_lowercase()))
            .map(|user| user.id)
            .collect();
        people.retain(|candidate| candidate != author);
        people.sort();
        people.dedup();
        let agents = members
            .iter()
            .filter(|member| member.kind() == MemberKind::Agent && names.contains(&member.id.to_lowercase()))
            .map(|member| member.id.clone())
            .collect();
        Ok(Mentions { people, agents })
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
