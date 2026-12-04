//! Reading conversations, their members and read state, and the realtime
//! `NOTIFY`; the statements that change them are in `writes`.

use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use systemprompt::database::DbPool;
use systemprompt::identifiers::UserId;

use super::{
    AccessRow, ConversationHeadRow, ConversationRow, EVENTS_CHANNEL, MemberRow, MessagingTx,
    NewestRow, UnreadRow,
};
use crate::ids::ConversationId;
use crate::models::ChannelSummary;

#[derive(Debug, Clone)]
pub(crate) struct ConversationRepository {
    read: Arc<PgPool>,
    pub(super) write: Arc<PgPool>,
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
                      c.visibility AS "visibility!",
                      c.turn_budget AS "turn_budget!",
                      ARRAY(SELECT o.user_id FROM msg_members o WHERE o.conversation_id = c.id
                            ORDER BY o.member_kind DESC, o.user_id) AS "members!",
                      ARRAY(SELECT o.member_kind FROM msg_members o WHERE o.conversation_id = c.id
                            ORDER BY o.member_kind DESC, o.user_id) AS "member_kinds!",
                      ARRAY(SELECT o.last_read_seq FROM msg_members o WHERE o.conversation_id = c.id
                            ORDER BY o.member_kind DESC, o.user_id) AS "member_reads!",
                      c.last_seq AS "last_seq!",
                      COALESCE(m.last_read_seq, 0) AS "last_read_seq!",
                      CASE WHEN m.user_id IS NULL THEN 0::BIGINT ELSE
                          (SELECT count(*) FROM msg_messages x
                           WHERE x.conversation_id = c.id AND x.seq > m.last_read_seq
                             AND NOT (x.author_kind = 'user' AND x.author_id = m.user_id)
                             AND x.deleted_at IS NULL) END AS "unread!",
                      (m.user_id IS NOT NULL) AS "is_member!",
                      c.agent_only AS "agent_only!",
                      COALESCE(c.created_by = $1 OR c.turn_owner = $1, false) AS "steers!",
                      c.created_at AS "created_at!"
               FROM msg_conversations c
               LEFT JOIN msg_members m
                      ON m.conversation_id = c.id AND m.user_id = $1 AND m.member_kind = 'user'
               WHERE m.user_id IS NOT NULL OR (c.kind = 'channel' AND c.agent_only)
               ORDER BY c.kind DESC, c.last_seq DESC, c.created_at"#,
            user.as_str(),
        )
        .fetch_all(self.write.as_ref())
        .await
    }

    pub(crate) async fn find_view(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<Option<ConversationRow>, sqlx::Error> {
        sqlx::query_as!(
            ConversationRow,
            r#"SELECT c.id AS "id!: ConversationId",
                      c.kind AS "kind!",
                      c.name,
                      c.visibility AS "visibility!",
                      c.turn_budget AS "turn_budget!",
                      ARRAY(SELECT o.user_id FROM msg_members o WHERE o.conversation_id = c.id
                            ORDER BY o.member_kind DESC, o.user_id) AS "members!",
                      ARRAY(SELECT o.member_kind FROM msg_members o WHERE o.conversation_id = c.id
                            ORDER BY o.member_kind DESC, o.user_id) AS "member_kinds!",
                      ARRAY(SELECT o.last_read_seq FROM msg_members o WHERE o.conversation_id = c.id
                            ORDER BY o.member_kind DESC, o.user_id) AS "member_reads!",
                      c.last_seq AS "last_seq!",
                      COALESCE(m.last_read_seq, 0) AS "last_read_seq!",
                      CASE WHEN m.user_id IS NULL THEN 0::BIGINT ELSE
                          (SELECT count(*) FROM msg_messages x
                           WHERE x.conversation_id = c.id AND x.seq > m.last_read_seq
                             AND NOT (x.author_kind = 'user' AND x.author_id = m.user_id)
                             AND x.deleted_at IS NULL) END AS "unread!",
                      (m.user_id IS NOT NULL) AS "is_member!",
                      c.agent_only AS "agent_only!",
                      COALESCE(c.created_by = $1 OR c.turn_owner = $1, false) AS "steers!",
                      c.created_at AS "created_at!"
               FROM msg_conversations c
               LEFT JOIN msg_members m
                      ON m.conversation_id = c.id AND m.user_id = $1 AND m.member_kind = 'user'
               WHERE c.id = $2"#,
            user.as_str(),
            conversation.as_str(),
        )
        .fetch_optional(self.write.as_ref())
        .await
    }

    pub(crate) async fn find_access_facts(
        &self,
        conversation: &ConversationId,
        user: &UserId,
    ) -> Result<Option<AccessRow>, sqlx::Error> {
        sqlx::query_as!(
            AccessRow,
            r#"SELECT c.kind AS "kind!",
                      c.visibility AS "visibility!",
                      EXISTS (SELECT 1 FROM msg_members m
                              WHERE m.conversation_id = c.id AND m.user_id = $2
                                AND m.member_kind = 'user') AS "is_member!",
                      c.agent_only AS "agent_only!"
               FROM msg_conversations c
               WHERE c.id = $1"#,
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
               WHERE c.id = $1 AND m.user_id = $2 AND m.member_kind = 'user'"#,
            conversation.as_str(),
            user.as_str(),
        )
        .fetch_optional(self.write.as_ref())
        .await
    }

    pub(crate) async fn find_head(
        &self,
        conversation: &ConversationId,
    ) -> Result<Option<ConversationHeadRow>, sqlx::Error> {
        sqlx::query_as!(
            ConversationHeadRow,
            r#"SELECT kind AS "kind!",
                      created_by AS "created_by!: UserId",
                      turn_owner AS "turn_owner: UserId"
               FROM msg_conversations WHERE id = $1"#,
            conversation.as_str(),
        )
        .fetch_optional(self.write.as_ref())
        .await
    }

    pub(crate) async fn find_dm(
        &self,
        dm_key: &str,
    ) -> Result<Option<ConversationId>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT id AS "id!: ConversationId" FROM msg_conversations WHERE dm_key = $1"#,
            dm_key,
        )
        .fetch_optional(self.write.as_ref())
        .await
    }

    pub(crate) async fn list_members(
        &self,
        conversation: &ConversationId,
    ) -> Result<Vec<MemberRow>, sqlx::Error> {
        sqlx::query_as!(
            MemberRow,
            r#"SELECT user_id AS "id!", member_kind AS "kind!" FROM msg_members
               WHERE conversation_id = $1 ORDER BY member_kind DESC, user_id"#,
            conversation.as_str(),
        )
        .fetch_all(self.write.as_ref())
        .await
    }

    pub(crate) async fn list_public_channels(
        &self,
        user: &UserId,
    ) -> Result<Vec<ChannelSummary>, sqlx::Error> {
        sqlx::query_as!(
            ChannelSummary,
            r#"SELECT c.id AS "id!: ConversationId",
                      c.name AS "name!",
                      (SELECT count(*) FROM msg_members o
                       WHERE o.conversation_id = c.id AND o.member_kind = 'user') AS "member_count!",
                      EXISTS (SELECT 1 FROM msg_members o
                              WHERE o.conversation_id = c.id AND o.user_id = $1
                                AND o.member_kind = 'user') AS "joined!"
               FROM msg_conversations c
               WHERE c.kind = 'channel' AND c.visibility = 'public' AND c.name IS NOT NULL
                 AND NOT c.agent_only
               ORDER BY lower(c.name)"#,
            user.as_str(),
        )
        .fetch_all(self.read.as_ref())
        .await
    }

    pub(crate) async fn list_unread(&self, user: &UserId) -> Result<Vec<UnreadRow>, sqlx::Error> {
        sqlx::query_as!(
            UnreadRow,
            r#"SELECT m.conversation_id AS "conversation_id!: ConversationId",
                      (SELECT count(*) FROM msg_messages x
                       WHERE x.conversation_id = m.conversation_id AND x.seq > m.last_read_seq
                         AND NOT (x.author_kind = 'user' AND x.author_id = m.user_id)
                         AND x.deleted_at IS NULL) AS "unread!"
               FROM msg_members m
               WHERE m.user_id = $1 AND m.member_kind = 'user'
               ORDER BY m.conversation_id"#,
            user.as_str(),
        )
        .fetch_all(self.read.as_ref())
        .await
    }

    pub(crate) async fn list_newest(
        &self,
        conversations: &[String],
    ) -> Result<Vec<NewestRow>, sqlx::Error> {
        sqlx::query_as!(
            NewestRow,
            r#"SELECT DISTINCT ON (x.conversation_id)
                      x.conversation_id AS "conversation_id!: ConversationId",
                      x.seq AS "seq!",
                      x.author_id AS "author_id!",
                      x.body AS "body!",
                      x.created_at AS "created_at!",
                      x.deleted_at
               FROM msg_messages x
               WHERE x.conversation_id = ANY($1)
               ORDER BY x.conversation_id, x.seq DESC"#,
            conversations,
        )
        .fetch_all(self.write.as_ref())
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
    pub agent_only: bool,
}
