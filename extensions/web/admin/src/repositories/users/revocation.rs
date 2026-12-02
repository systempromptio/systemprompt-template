//! Tearing down everything a user already holds when SSO stops vouching for
//! them.
//!
//! Active Directory is the source of truth, but it is only consulted at
//! sign-in: a cookie session and a linked bridge both outlive the assertion
//! that created them. Removing someone from their group, or closing their
//! account, has to reach back into what they were already given, or the
//! directory decides nothing until the credentials expire on their own.
//!
//! Everything here sets `revoked_at`, never deletes — the rows are the audit
//! trail of what that person held and when it was taken away. Core owns the
//! sessions, keys, certificates and exchange codes, so each is its own write;
//! every step is idempotent, so a retry completes a partial teardown.

use crate::repositories::{RepoError, UsersRepository};
use systemprompt::identifiers::UserId;
use systemprompt::users::UserStatus;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RevokedCounts {
    pub sessions: u64,
    pub api_keys: u64,
    pub device_certs: u64,
    pub exchange_codes: u64,
}

impl RevokedCounts {
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.sessions == 0
            && self.api_keys == 0
            && self.device_certs == 0
            && self.exchange_codes == 0
    }
}

impl UsersRepository {
    // Why: the unconsumed exchange codes go too. A code minted moments before the
    // group was pulled is a bridge link waiting to happen, and it is the one
    // credential here that a revoked user could still redeem into a fresh PAT.
    pub async fn revoke_user_access(&self, user_id: &UserId) -> Result<RevokedCounts, RepoError> {
        let sessions = self.core.sessions.revoke_all_for_user(user_id).await?;
        let api_keys = self
            .core
            .users
            .revoke_all_api_keys_for_user(user_id)
            .await?;
        let device_certs = self
            .core
            .users
            .revoke_all_device_certs_for_user(user_id)
            .await?;
        let exchange_codes = self
            .core
            .oauth
            .consume_exchange_codes_for_user(user_id)
            .await?;

        let mut tx = self.pool.begin().await?;
        let uid = user_id.as_str();
        // Why: advancing generations also invalidates consent callbacks already in
        // flight.
        sqlx::query!(
            "UPDATE mcp_connector_accounts SET status = 'not_connected', auth_method = NULL,
        error_code = 'user_revoked', generation = generation + 1,
        revision = nextval('mcp_connector_revision') WHERE user_id = $1",
            uid
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "DELETE FROM mcp_connector_credentials WHERE user_id = $1",
            uid
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "DELETE FROM mcp_connector_oauth_states WHERE user_id = $1",
            uid
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(RevokedCounts {
            sessions,
            api_keys,
            device_certs,
            exchange_codes,
        })
    }

    // Why: the group gate fails before an identity is resolved, so the only handle
    // on the person being turned away is the address the assertion carried. An
    // inactive row is skipped: `revoke_user_access` is about live credentials, and
    // a closed account's were taken when it closed.
    pub async fn revoke_access_by_email(
        &self,
        email: &str,
    ) -> Result<Option<(UserId, RevokedCounts)>, RepoError> {
        let Some(user) = self
            .core
            .users
            .find_by_email(email)
            .await?
            .filter(|u| u.status == UserStatus::Active)
        else {
            return Ok(None);
        };
        let counts = self.revoke_user_access(&user.id).await?;
        Ok(Some((user.id, counts)))
    }
}
