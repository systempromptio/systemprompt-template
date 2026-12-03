//! Conversations, their members, read state and the realtime `NOTIFY`.

use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use systemprompt::database::DbPool;
use systemprompt::identifiers::UserId;

use super::{ConversationHeadRow, ConversationRow, EVENTS_CHANNEL, MessagingTx, UnreadRow};
use crate::ids::ConversationId;

#[derive(Debug, Clone)]
pub(crate) struct ConversationRepository {
    read: Arc<PgPool>,
    write: Arc<PgPool>,
}

impl ConversationRepository {
    pub(crate) fn new(db: &DbPool) -> Self {
        Self {
            read: db.pool(),
            write: db.write_pool(),
        }
    }

    pub(crate) async fn begin(&self) -> Result<MessagingTx, sqlx::Error> {
        self.write.begin().await
    }

    pub(crate) async fn list_for_user(
        &self,
        user: &UserId,
    ) -> Result<Vec<ConversationRow>, sqlx::Error> {
        sqlx::query_as!(
            ConversationRow,
            r#"SELECT c.id AS "id!: ConversationId",
                      c.kind AS "kind!",
                      c.name,
                      ARRAY(SELECT o.user_id FROM msg_members o
                            WHERE o.conversation_id = c.id ORDER BY o.user_id) AS "members!",
                      c.last_seq AS "last_seq!",
                      m.last_read_seq AS "last_read_seq!",
                      (SELECT count(*) FROM msg_messages x
                       WHERE x.conversation_id = c.id AND x.seq > m.last_read_seq
                         AND x.author_id <> m.user_id AND x.deleted_at IS NULL) AS "unread!",
                      c.created_at AS "created_at!"
               FROM msg_conversations c
               JOIN msg_members m ON m.conversation_id = c.id
               WHERE m.user_id = $1
               ORDER BY c.kind DESC, c.last_seq DESC, c.created_at"#,
            user.as_str(),
        )
        .fetch_all(self.read.as_ref())
        .await
    }

    pub(crate) async fn find_member_view(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<Option<ConversationRow>, sqlx::Error> {
        sqlx::query_as!(
            ConversationRow,
            r#"SELECT c.id AS "id!: ConversationId",
                      c.kind AS "kind!",
                      c.name,
                      ARRAY(SELECT o.user_id FROM msg_members o
                            WHERE o.conversation_id = c.id ORDER BY o.user_id) AS "members!",
                      c.last_seq AS "last_seq!",
                      m.last_read_seq AS "last_read_seq!",
                      (SELECT count(*) FROM msg_messages x
                       WHERE x.conversation_id = c.id AND x.seq > m.last_read_seq
                         AND x.author_id <> m.user_id AND x.deleted_at IS NULL) AS "unread!",
                      c.created_at AS "created_at!"
               FROM msg_conversations c
               JOIN msg_members m ON m.conversation_id = c.id
               WHERE c.id = $1 AND m.user_id = $2"#,
            conversation.as_str(),
            user.as_str(),
        )
        .fetch_optional(self.write.as_ref())
        .await
    }

    pub(crate) async fn find_kind_if_member(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<Option<String>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT c.kind AS "kind!"
               FROM msg_conversations c
               JOIN msg_members m ON m.conversation_id = c.id
               WHERE c.id = $1 AND m.user_id = $2"#,
            conversation.as_str(),
            user.as_str(),
        )
        .fetch_optional(self.read.as_ref())
        .await
    }

    pub(crate) async fn find_head(
        &self,
        conversation: &ConversationId,
    ) -> Result<Option<ConversationHeadRow>, sqlx::Error> {
        sqlx::query_as!(
            ConversationHeadRow,
            r#"SELECT created_by AS "created_by!: UserId"
               FROM msg_conversations WHERE id = $1"#,
            conversation.as_str(),
        )
        .fetch_optional(self.read.as_ref())
        .await
    }

    pub(crate) async fn find_dm(&self, dm_key: &str) -> Result<Option<ConversationId>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT id AS "id!: ConversationId" FROM msg_conversations WHERE dm_key = $1"#,
            dm_key,
        )
        .fetch_optional(self.write.as_ref())
        .await
    }

    pub(crate) async fn list_member_ids(
        &self,
        conversation: &ConversationId,
    ) -> Result<Vec<UserId>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT user_id AS "user_id!: UserId" FROM msg_members
               WHERE conversation_id = $1 ORDER BY user_id"#,
            conversation.as_str(),
        )
        .fetch_all(self.write.as_ref())
        .await
    }

    pub(crate) async fn insert_conversation(
        conn: &mut PgConnection,
        new: NewConversation<'_>,
    ) -> Result<Option<ConversationId>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"INSERT INTO msg_conversations (id, kind, name, dm_key, created_by)
               VALUES ($1, $2, $3, $4, $5)
               ON CONFLICT DO NOTHING
               RETURNING id AS "id!: ConversationId""#,
            new.id.as_str(),
            new.kind,
            new.name,
            new.dm_key,
            new.created_by.as_str(),
        )
        .fetch_optional(conn)
        .await
    }

    pub(crate) async fn insert_member(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            r#"INSERT INTO msg_members (conversation_id, user_id) VALUES ($1, $2)
               ON CONFLICT (conversation_id, user_id) DO NOTHING"#,
            conversation.as_str(),
            user.as_str(),
        )
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }

    pub(crate) async fn delete_member(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            "DELETE FROM msg_members WHERE conversation_id = $1 AND user_id = $2",
            conversation.as_str(),
            user.as_str(),
        )
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }

    pub(crate) async fn update_last_read(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        user: &UserId,
        seq: i64,
    ) -> Result<Option<i64>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"UPDATE msg_members m
               SET last_read_seq = GREATEST(m.last_read_seq, LEAST($3, c.last_seq))
               FROM msg_conversations c
               WHERE c.id = m.conversation_id AND m.conversation_id = $1 AND m.user_id = $2
               RETURNING m.last_read_seq AS "last_read_seq!""#,
            conversation.as_str(),
            user.as_str(),
            seq,
        )
        .fetch_optional(conn)
        .await
    }

    pub(crate) async fn list_unread(&self, user: &UserId) -> Result<Vec<UnreadRow>, sqlx::Error> {
        sqlx::query_as!(
            UnreadRow,
            r#"SELECT m.conversation_id AS "conversation_id!: ConversationId",
                      (SELECT count(*) FROM msg_messages x
                       WHERE x.conversation_id = m.conversation_id AND x.seq > m.last_read_seq
                         AND x.author_id <> m.user_id AND x.deleted_at IS NULL) AS "unread!"
               FROM msg_members m
               WHERE m.user_id = $1
               ORDER BY m.conversation_id"#,
            user.as_str(),
        )
        .fetch_all(self.read.as_ref())
        .await
    }

    pub(crate) async fn notify(
        conn: &mut PgConnection,
        conversation: &ConversationId,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"SELECT 1 AS "notified!" FROM pg_notify($1, $2)"#,
            EVENTS_CHANNEL,
            conversation.as_str(),
        )
        .fetch_one(conn)
        .await?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct NewConversation<'a> {
    pub id: &'a ConversationId,
    pub kind: &'a str,
    pub name: Option<&'a str>,
    pub dm_key: Option<&'a str>,
    pub created_by: &'a UserId,
}
