//! Federated identities linked to a local account, as the user-detail page
//! lists them.

use systemprompt::identifiers::UserId;

use crate::repositories::{RepoError, UsersRepository};

impl UsersRepository {
    // Why: the Identity tab lists every provider that vouches for this account, not
    // just the most recent one `find_identity_envelope` returns — an admin
    // unlinking Slack needs to see that Slack is linked while ADFS also is.
    pub async fn list_linked_identities(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<LinkedIdentityRow>, RepoError> {
        Ok(self
            .core
            .users
            .list_federated_for_user(user_id)
            .await?
            .into_iter()
            .map(|row| LinkedIdentityRow {
                issuer: row.issuer,
                external_sub: row.external_sub,
                linked_at: row.created_at,
                last_seen_at: row.last_seen_at,
            })
            .collect())
    }
}

/// One identity provider mapping, as the user-detail page lists them.
#[derive(Debug, Clone, serde::Serialize)]
pub struct LinkedIdentityRow {
    pub issuer: String,
    pub external_sub: String,
    pub linked_at: chrono::DateTime<chrono::Utc>,
    pub last_seen_at: chrono::DateTime<chrono::Utc>,
}
