//! Lookups the members directory and conversation modes add, and the repair
//! of a conversation whose creator is no longer one of its members.

use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use systemprompt::database::DbPool;
use systemprompt::identifiers::UserId;

use crate::ids::ConversationId;

#[derive(Debug)]
pub(crate) struct DmKeyRow {
    pub dm_key: String,
    pub id: ConversationId,
}

#[derive(Debug)]
pub(crate) struct SenderKindsRow {
    pub conversation_id: ConversationId,
    pub kinds: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct DirectoryRepository {
    read: Arc<PgPool>,
}

impl DirectoryRepository {
    pub(crate) fn new(db: &DbPool) -> Self {
        Self { read: db.pool() }
    }

    pub(crate) async fn list_dms_by_keys(
        &self,
        keys: &[String],
    ) -> Result<Vec<DmKeyRow>, sqlx::Error> {
        sqlx::query_as!(
            DmKeyRow,
            r#"SELECT dm_key AS "dm_key!", id AS "id!: ConversationId"
               FROM msg_conversations
               WHERE dm_key = ANY($1::text[])"#,
            keys,
        )
        .fetch_all(self.read.as_ref())
        .await
    }

    pub(crate) async fn list_recent_sender_kinds(
        &self,
        conversations: &[String],
        window: i64,
    ) -> Result<Vec<SenderKindsRow>, sqlx::Error> {
        sqlx::query_as!(
            SenderKindsRow,
            r#"SELECT c.id AS "conversation_id!: ConversationId",
                      ARRAY(SELECT DISTINCT ON (r.author_id) r.author_kind
                            FROM (SELECT x.author_id, x.author_kind, x.seq FROM msg_messages x
                                  WHERE x.conversation_id = c.id AND x.deleted_at IS NULL
                                  ORDER BY x.seq DESC LIMIT $2) r
                            ORDER BY r.author_id, r.seq DESC) AS "kinds!"
               FROM UNNEST($1::text[]) AS c(id)"#,
            conversations,
            window,
        )
        .fetch_all(self.read.as_ref())
        .await
    }

    pub(crate) async fn settle_owner(
        conn: &mut PgConnection,
        conversation: &ConversationId,
    ) -> Result<Option<UserId>, sqlx::Error> {
        sqlx::query!(
            r#"UPDATE msg_conversations c
               SET created_by = (SELECT m.user_id FROM msg_members m WHERE m.conversation_id = c.id
                                 ORDER BY m.joined_at, m.user_id LIMIT 1)
               WHERE c.id = $1
                 AND EXISTS (SELECT 1 FROM msg_members m WHERE m.conversation_id = c.id)
                 AND NOT EXISTS (SELECT 1 FROM msg_members m
                                 WHERE m.conversation_id = c.id AND m.user_id = c.created_by)"#,
            conversation.as_str(),
        )
        .execute(&mut *conn)
        .await?;
        sqlx::query_scalar!(
            r#"SELECT created_by AS "created_by!: UserId" FROM msg_conversations WHERE id = $1"#,
            conversation.as_str(),
        )
        .fetch_optional(conn)
        .await
    }
}
