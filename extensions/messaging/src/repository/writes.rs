//! The statements that change a conversation: creating it, its shape and
//! turn budget, who is in it, and how far each member has read.

use sqlx::PgConnection;
use systemprompt::identifiers::UserId;

use super::{ConversationRepository, NewConversation};
use crate::ids::ConversationId;

impl ConversationRepository {
    pub(crate) async fn insert_conversation(
        conn: &mut PgConnection,
        new: NewConversation<'_>,
    ) -> Result<Option<ConversationId>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"INSERT INTO msg_conversations (id, kind, name, dm_key, created_by, agent_only)
               VALUES ($1, $2, $3, $4, $5, $6)
               ON CONFLICT DO NOTHING
               RETURNING id AS "id!: ConversationId""#,
            new.id.as_str(),
            new.kind,
            new.name,
            new.dm_key,
            new.created_by.as_str(),
            new.agent_only,
        )
        .fetch_optional(conn)
        .await
    }

    pub(crate) async fn set_shape(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        visibility: &str,
        turn_budget: i32,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            "UPDATE msg_conversations SET visibility = $2, turn_budget = $3 WHERE id = $1",
            conversation.as_str(),
            visibility,
            turn_budget,
        )
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }

    pub(crate) async fn set_turn_budget(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        turn_budget: i32,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            "UPDATE msg_conversations SET turn_budget = $2 WHERE id = $1",
            conversation.as_str(),
            turn_budget,
        )
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }

    pub(crate) async fn insert_member(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            r#"INSERT INTO msg_members (conversation_id, user_id, member_kind) VALUES ($1, $2, 'user')
               ON CONFLICT (conversation_id, user_id) DO NOTHING"#,
            conversation.as_str(),
            user.as_str(),
        )
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }

    pub(crate) async fn insert_agent_member(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        agent: &str,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            r#"INSERT INTO msg_members (conversation_id, user_id, member_kind) VALUES ($1, $2, 'agent')
               ON CONFLICT (conversation_id, user_id) DO NOTHING"#,
            conversation.as_str(),
            agent,
        )
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }

    pub(crate) async fn delete_member(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        member: &str,
        member_kind: &str,
    ) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!(
            "DELETE FROM msg_members WHERE conversation_id = $1 AND user_id = $2 AND member_kind = $3",
            conversation.as_str(),
            member,
            member_kind,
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
                 AND m.member_kind = 'user'
               RETURNING m.last_read_seq AS "last_read_seq!""#,
            conversation.as_str(),
            user.as_str(),
            seq,
        )
        .fetch_optional(conn)
        .await
    }
}
