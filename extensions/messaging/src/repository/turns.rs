//! What the agent responder reads about a conversation, and the advisory lock
//! that keeps one agent chain per conversation running across replicas.

use sqlx::{Connection, PgConnection};
use systemprompt::identifiers::UserId;

use super::ConversationRepository;
use crate::ids::ConversationId;

const LOCK_PREFIX: &str = "msg_responder:";

pub(crate) struct TurnFacts {
    pub kind: String,
    pub owner: String,
    pub agent_only: bool,
}

pub(crate) struct ResponderLock {
    conn: PgConnection,
    key: String,
}

impl ResponderLock {
    pub(crate) async fn release(mut self) -> Result<(), sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT pg_advisory_unlock(hashtextextended($1, 0)) AS "released!""#,
            self.key,
        )
        .fetch_one(&mut self.conn)
        .await?;
        self.conn.close().await
    }
}

impl ConversationRepository {
    pub(crate) async fn lock_responder(
        &self,
        conversation: &ConversationId,
    ) -> Result<ResponderLock, sqlx::Error> {
        let mut conn = self.write.acquire().await?.detach();
        let key = format!("{LOCK_PREFIX}{}", conversation.as_str());
        sqlx::query_scalar!(
            r#"SELECT true AS "locked!" FROM pg_advisory_lock(hashtextextended($1, 0))"#,
            key,
        )
        .fetch_one(&mut conn)
        .await?;
        Ok(ResponderLock { conn, key })
    }

    pub(crate) async fn update_spend_turn(
        &self,
        conversation: &ConversationId,
    ) -> Result<Option<i32>, sqlx::Error> {
        sqlx::query_scalar!(
            "UPDATE msg_conversations SET turn_budget = turn_budget - 1
             WHERE id = $1 AND turn_budget > 0 RETURNING turn_budget",
            conversation.as_str(),
        )
        .fetch_optional(self.write.as_ref())
        .await
    }

    pub(crate) async fn find_turn_facts(
        &self,
        conversation: &ConversationId,
    ) -> Result<Option<TurnFacts>, sqlx::Error> {
        sqlx::query_as!(
            TurnFacts,
            r#"SELECT kind AS "kind!", COALESCE(turn_owner, created_by) AS "owner!",
                      agent_only AS "agent_only!"
               FROM msg_conversations WHERE id = $1"#,
            conversation.as_str(),
        )
        .fetch_optional(self.write.as_ref())
        .await
    }

    pub(crate) async fn set_turn_owner(
        conn: &mut PgConnection,
        conversation: &ConversationId,
        owner: &UserId,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "UPDATE msg_conversations SET turn_owner = $2 WHERE id = $1",
            conversation.as_str(),
            owner.as_str(),
        )
        .execute(conn)
        .await?;
        Ok(())
    }
}
