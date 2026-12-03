//! Messages and their document attachments.

use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use systemprompt::database::DbPool;
use systemprompt::identifiers::{DocumentId, UserId};

use super::MessageRow;
use crate::authorship::PostedBy;
use crate::ids::{ChatMessageId, ConversationId};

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
        new: NewMessage<'_>,
    ) -> Result<i64, sqlx::Error> {
        let NewMessage {
            id,
            conversation,
            author,
            posted_by,
            body,
        } = new;
        let seq = sqlx::query_scalar!(
            r#"UPDATE msg_conversations SET last_seq = last_seq + 1 WHERE id = $1
               RETURNING last_seq AS "seq!""#,
            conversation.as_str(),
        )
        .fetch_one(&mut *conn)
        .await?;
        sqlx::query!(
            "INSERT INTO msg_messages (id, conversation_id, seq, author_id, body, author_kind, agent_label)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
            id.as_str(),
            conversation.as_str(),
            seq,
            author.as_str(),
            body,
            posted_by.kind.as_str(),
            posted_by.agent_label.as_deref(),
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
                      x.author_id AS "author_id!: UserId",
                      x.author_kind AS "author_kind!",
                      x.agent_label,
                      x.body AS "body!",
                      ARRAY(SELECT a.document_id FROM msg_attachments a
                            WHERE a.message_id = x.id ORDER BY a.document_id) AS "attachments!",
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
                      x.author_id AS "author_id!: UserId",
                      x.author_kind AS "author_kind!",
                      x.agent_label,
                      x.body AS "body!",
                      ARRAY(SELECT a.document_id FROM msg_attachments a
                            WHERE a.message_id = x.id ORDER BY a.document_id) AS "attachments!",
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
             WHERE conversation_id = $1 AND id = $2 AND author_id = $3 AND deleted_at IS NULL",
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
             WHERE conversation_id = $1 AND id = $2 AND author_id = $3 AND deleted_at IS NULL",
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
            r#"SELECT DISTINCT a.document_id AS "document_id!: DocumentId"
               FROM msg_attachments a
               JOIN msg_messages x ON x.id = a.message_id
               WHERE x.conversation_id = $1 AND x.deleted_at IS NULL"#,
            conversation.as_str(),
        )
        .fetch_all(self.read.as_ref())
        .await
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct NewMessage<'a> {
    pub id: &'a ChatMessageId,
    pub conversation: &'a ConversationId,
    pub author: &'a UserId,
    pub posted_by: &'a PostedBy,
    pub body: &'a str,
}
