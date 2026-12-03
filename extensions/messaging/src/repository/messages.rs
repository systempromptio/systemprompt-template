//! Messages and their document attachments.

use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use systemprompt::database::DbPool;
use systemprompt::identifiers::{DocumentId, UserId};
use systemprompt_messaging_wire::{AuthorKind, Card};

use super::MessageRow;
use crate::ids::{ChatMessageId, ConversationId};
use crate::rules::{author_kind_str, card_kind_str};

#[derive(Debug, Clone, Copy)]
pub(crate) struct NewMessage<'a> {
    pub id: &'a ChatMessageId,
    pub conversation: &'a ConversationId,
    pub author: &'a str,
    pub author_kind: AuthorKind,
    pub body: &'a str,
    pub card: Option<&'a Card>,
}

#[derive(Debug, Clone)]
pub(crate) struct MessageRepository {
    read: Arc<PgPool>,
    write: Arc<PgPool>,
}

impl MessageRepository {
    pub(crate) fn new(db: &DbPool) -> Self {
        Self {
            read: db.pool(),
            write: db.write_pool(),
        }
    }

    pub(crate) async fn insert_message(
        conn: &mut PgConnection,
        id: &ChatMessageId,
        conversation: &ConversationId,
        author: &UserId,
        body: &str,
    ) -> Result<i64, sqlx::Error> {
        Self::insert_authored_message(
            conn,
            NewMessage {
                id,
                conversation,
                author: author.as_str(),
                author_kind: AuthorKind::User,
                body,
                card: None,
            },
        )
        .await
    }

    pub(crate) async fn insert_authored_message(
        conn: &mut PgConnection,
        new: NewMessage<'_>,
    ) -> Result<i64, sqlx::Error> {
        let seq = sqlx::query_scalar!(
            r#"UPDATE msg_conversations SET last_seq = last_seq + 1 WHERE id = $1
               RETURNING last_seq AS "seq!""#,
            new.conversation.as_str(),
        )
        .fetch_one(&mut *conn)
        .await?;
        sqlx::query!(
            "INSERT INTO msg_messages
                 (id, conversation_id, seq, author_id, author_kind, body, card_kind, card_id, card_title)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
            new.id.as_str(),
            new.conversation.as_str(),
            seq,
            new.author,
            author_kind_str(new.author_kind),
            new.body,
            new.card.map(|card| card_kind_str(card.kind)),
            new.card.map(|card| card.id.as_str()),
            new.card.map(|card| card.title.as_str()),
        )
        .execute(conn)
        .await?;
        Ok(seq)
    }

    pub(crate) async fn insert_attachment(
        conn: &mut PgConnection,
        message: &ChatMessageId,
        document: &DocumentId,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO msg_attachments (message_id, document_id) VALUES ($1, $2)
             ON CONFLICT (message_id, document_id) DO NOTHING",
            message.as_str(),
            document.as_str(),
        )
        .execute(conn)
        .await?;
        Ok(())
    }

    pub(crate) async fn list_page(
        &self,
        conversation: &ConversationId,
        before_seq: Option<i64>,
        after_seq: Option<i64>,
        limit: i64,
    ) -> Result<Vec<MessageRow>, sqlx::Error> {
        let mut rows = sqlx::query_as!(
            MessageRow,
            r#"SELECT x.id AS "id!: ChatMessageId",
                      x.conversation_id AS "conversation_id!: ConversationId",
                      x.seq AS "seq!",
                      x.author_id AS "author_id!",
                      x.author_kind AS "author_kind!",
                      x.body AS "body!",
                      ARRAY(SELECT a.document_id FROM msg_attachments a
                            WHERE a.message_id = x.id ORDER BY a.document_id) AS "attachments!",
                      x.card_kind,
                      x.card_id,
                      x.card_title,
                      x.created_at AS "created_at!",
                      x.edited_at,
                      x.deleted_at
               FROM msg_messages x
               WHERE x.conversation_id = $1
                 AND ($2::BIGINT IS NULL OR x.seq < $2)
                 AND ($3::BIGINT IS NULL OR x.seq > $3)
               ORDER BY CASE WHEN $3::BIGINT IS NULL THEN -x.seq ELSE x.seq END
               LIMIT $4"#,
            conversation.as_str(),
            before_seq,
            after_seq,
            limit,
        )
        .fetch_all(self.read.as_ref())
        .await?;
        rows.sort_by_key(|row| row.seq);
        Ok(rows)
    }

    pub(crate) async fn find_message(
        &self,
        conversation: &ConversationId,
        message: &ChatMessageId,
    ) -> Result<Option<MessageRow>, sqlx::Error> {
        sqlx::query_as!(
            MessageRow,
            r#"SELECT x.id AS "id!: ChatMessageId",
                      x.conversation_id AS "conversation_id!: ConversationId",
                      x.seq AS "seq!",
                      x.author_id AS "author_id!",
                      x.author_kind AS "author_kind!",
                      x.body AS "body!",
                      ARRAY(SELECT a.document_id FROM msg_attachments a
                            WHERE a.message_id = x.id ORDER BY a.document_id) AS "attachments!",
                      x.card_kind,
                      x.card_id,
                      x.card_title,
                      x.created_at AS "created_at!",
                      x.edited_at,
                      x.deleted_at
               FROM msg_messages x
               WHERE x.conversation_id = $1 AND x.id = $2"#,
            conversation.as_str(),
            message.as_str(),
        )
        .fetch_optional(self.write.as_ref())
        .await
    }

    pub(crate) async fn update_body(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        message: &ChatMessageId,
        author: &UserId,
        body: &str,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            "UPDATE msg_messages SET body = $4, edited_at = CURRENT_TIMESTAMP
             WHERE conversation_id = $1 AND id = $2 AND author_id = $3 AND author_kind = 'user' AND deleted_at IS NULL",
            conversation.as_str(),
            message.as_str(),
            author.as_str(),
            body,
        )
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }

    pub(crate) async fn delete_message(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        message: &ChatMessageId,
        author: &UserId,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            "UPDATE msg_messages SET body = '', deleted_at = CURRENT_TIMESTAMP
             WHERE conversation_id = $1 AND id = $2 AND author_id = $3 AND author_kind = 'user' AND deleted_at IS NULL",
            conversation.as_str(),
            message.as_str(),
            author.as_str(),
        )
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }

    pub(crate) async fn list_conversation_documents(
        &self,
        conversation: &ConversationId,
    ) -> Result<Vec<DocumentId>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT DISTINCT d.document_id AS "document_id!: DocumentId"
               FROM (SELECT a.document_id
                     FROM msg_attachments a
                     JOIN msg_messages x ON x.id = a.message_id
                     WHERE x.conversation_id = $1 AND x.deleted_at IS NULL
                     UNION
                     SELECT x.card_id AS document_id
                     FROM msg_messages x
                     WHERE x.conversation_id = $1 AND x.deleted_at IS NULL
                       AND x.card_kind = 'document') d
               WHERE d.document_id IS NOT NULL"#,
            conversation.as_str(),
        )
        .fetch_all(self.read.as_ref())
        .await
    }
}
