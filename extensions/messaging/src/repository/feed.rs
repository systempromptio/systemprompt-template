//! The statement the team feed adds: a channel found by name. The people a
//! new channel starts with come from core's user repository, not SQL here.

use sqlx::PgConnection;

use super::ConversationRepository;
use crate::ids::ConversationId;

impl ConversationRepository {
    pub(crate) async fn find_channel(
        conn: &mut PgConnection,
        name: &str,
    ) -> Result<Option<ConversationId>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT id AS "id!: ConversationId" FROM msg_conversations
               WHERE kind = 'channel' AND lower(name) = lower($1)"#,
            name,
        )
        .fetch_optional(conn)
        .await
    }
}
