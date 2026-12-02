//! Sign-in sessions belonging to a user, and revoking them.
//!
//! Named `signin_*` throughout because `users::queries::list_user_sessions`
//! already exists and means something else entirely — a Claude Code work
//! session out of `plugin_session_summaries`. These are `user_sessions` rows:
//! credentials, not activity.
//!
//! `user_sessions` is core-owned; these read and revoke through core's user and
//! session repositories. Revoking is an `UPDATE`, never a `DELETE`: the row
//! carries that session's request counts, cost, and traffic attribution, and
//! the analytics rollups read it. Ending a session must not rewrite history.

use crate::repositories::{RepoError, UsersRepository};
use systemprompt::identifiers::{SessionId, UserId};
use systemprompt::users::UserSession;

impl UsersRepository {
    // Why: Every session recorded for a user, newest first — revoked ones included,
    // so the page can show that an action took effect rather than a row vanishing.
    pub async fn list_signin_sessions(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<UserSession>, RepoError> {
        Ok(self.core.users.list_recent_sessions(user_id, 200).await?)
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
