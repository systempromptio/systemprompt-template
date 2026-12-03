//! Pending document grants: what a sharer still owes a member who joined or
//! was added without the sharer's bearer, held until the sharer next acts.

use sqlx::PgConnection;
use systemprompt::identifiers::{DocumentId, UserId};

use super::{ConversationRepository, PendingGrantRow};
use crate::ids::ConversationId;

impl ConversationRepository {
    pub(crate) async fn insert_pending_grants(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        member: &UserId,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            r#"INSERT INTO msg_pending_grants (conversation_id, document_id, sharer_id, member_id)
               SELECT DISTINCT $1, d.document_id, d.author_id, $2
               FROM (SELECT a.document_id, x.author_id
                     FROM msg_attachments a
                     JOIN msg_messages x ON x.id = a.message_id
                     WHERE x.conversation_id = $1 AND x.deleted_at IS NULL AND x.author_kind = 'user'
                     UNION
                     SELECT x.card_id AS document_id, x.author_id
                     FROM msg_messages x
                     WHERE x.conversation_id = $1 AND x.deleted_at IS NULL
                       AND x.author_kind = 'user' AND x.card_kind = 'document') d
               WHERE d.document_id IS NOT NULL AND d.author_id <> $2
               ON CONFLICT DO NOTHING"#,
            conversation.as_str(),
            member.as_str(),
        )
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }

    pub(crate) async fn list_pending_grants(
        &self,
        conversation: &ConversationId,
        sharer: &UserId,
    ) -> Result<Vec<PendingGrantRow>, sqlx::Error> {
        sqlx::query_as!(
            PendingGrantRow,
            r#"SELECT document_id AS "document_id!: DocumentId", member_id AS "member_id!: UserId"
               FROM msg_pending_grants
               WHERE conversation_id = $1 AND sharer_id = $2
               ORDER BY document_id, member_id"#,
            conversation.as_str(),
            sharer.as_str(),
        )
        .fetch_all(self.write.as_ref())
        .await
    }

    pub(crate) async fn delete_pending_grant(
        &self,
        conversation: &ConversationId,
        sharer: &UserId,
        grant: &PendingGrantRow,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            "DELETE FROM msg_pending_grants
             WHERE conversation_id = $1 AND sharer_id = $2 AND document_id = $3 AND member_id = $4",
            conversation.as_str(),
            sharer.as_str(),
            grant.document_id.as_str(),
            grant.member_id.as_str(),
        )
        .execute(self.write.as_ref())
        .await?;
        Ok(done.rows_affected())
    }

    pub(crate) async fn delete_member_pending_grants(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        member: &UserId,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            "DELETE FROM msg_pending_grants WHERE conversation_id = $1 AND member_id = $2",
            conversation.as_str(),
            member.as_str(),
        )
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }
}
