//! Sign-in sessions belonging to a user, and revoking them.
//!
//! Named `signin_*` throughout because `users::queries::list_user_sessions`
//! already exists and means something else entirely — a Claude Code work
//! session out of `plugin_session_summaries`. These are `user_sessions` rows:
//! credentials, not activity.
//!
//! `user_sessions` is core-owned and already carries `revoked_at` plus its
//! partial index; nothing in this fork wrote the column until now, so ending a
//! session was a CLI-only act. The admin surface is expected to need no shell
//! access (REQ-001), which is what these functions close.
//!
//! Revoking is an `UPDATE`, never a `DELETE`: the row carries that session's
//! request counts, cost, and traffic attribution, and the analytics rollups
//! read it. Ending a session must not rewrite history.

use crate::repositories::{RepoError, UsersRepository};
use chrono::{DateTime, Utc};
use systemprompt::identifiers::{SessionId, UserId};

#[derive(Debug, Clone, serde::Serialize)]
pub struct SigninSessionRow {
    pub session_id: SessionId,
    pub started_at: DateTime<Utc>,
    pub last_activity_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    // Why: `web`, `bridge`, `cli`, `api`, `oauth`, `mcp` — which door this session
    // came in through, so an admin can tell a browser login from a bridge.
    pub session_source: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub request_count: i32,
}

impl UsersRepository {
    // Why: Every session recorded for a user, newest first — revoked ones included,
    // so the page can show that an action took effect rather than a row vanishing.
    pub async fn list_signin_sessions(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<SigninSessionRow>, sqlx::Error> {
        sqlx::query_as!(
            SigninSessionRow,
            r#"SELECT
               s.session_id AS "session_id!: SessionId",
               s.started_at,
               s.last_activity_at,
               s.expires_at,
               s.revoked_at,
               s.session_source,
               s.ip_address,
               s.user_agent,
               s.request_count
           FROM user_sessions s
           WHERE s.user_id = $1
           ORDER BY s.last_activity_at DESC
           LIMIT 200"#,
            user_id.as_str(),
        )
        .fetch_all(&self.pool)
        .await
    }

    // Why: Revoke one session. Returns whether a row moved — a session already
    // revoked, or belonging to another user, reports `false` rather than erroring,
    // so the handler can answer 404 without a second lookup.
    //
    // The `user_id` predicate is not redundant with the primary key: it is what
    // stops a session id lifted from one user's page ending another user's
    // session.
    pub async fn revoke_signin_session(
        &self,
        user_id: &UserId,
        session_id: &SessionId,
    ) -> Result<bool, RepoError> {
        let owned = self
            .core
            .sessions
            .find_active_by_id(session_id)
            .await?
            .is_some_and(|s| s.user_id.as_ref() == Some(user_id));
        if owned {
            self.core.sessions.revoke_session(session_id).await?;
        }
        Ok(owned)
    }

    pub async fn revoke_all_signin_sessions(&self, user_id: &UserId) -> Result<u64, RepoError> {
        Ok(self.core.sessions.revoke_all_for_user(user_id).await?)
    }
}
