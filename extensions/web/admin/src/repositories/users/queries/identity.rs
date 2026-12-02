//! The whole federated identity of one caller.
//!
//! Assembled for `GET /api/public/bridge/whoami`, which answers the desktop
//! bridge's "who am I signed in as": the core account and its most recently
//! used federated link, with the template's group and project ids.

use crate::repositories::{RepoError, UsersRepository};
use chrono::{DateTime, Utc};
use systemprompt::identifiers::UserId;

/// Everything known about a caller's identity, except the AD group names the
/// directory asserted.
///
/// Those live on the `group_members.source_ad_group` column and are read by
/// [`crate::repositories::groups::members::list_source_ad_groups`]; the group
/// and project ids they resolved to come back here.
#[derive(Debug, Clone)]
pub struct IdentityEnvelope {
    pub user_id: UserId,
    pub username: String,
    pub email: String,
    pub display_name: Option<String>,
    pub status: String,
    pub email_verified: bool,
    pub roles: Vec<String>,
    pub group_ids: Vec<String>,
    pub project_ids: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub idp_issuer: Option<String>,
    pub external_sub: Option<String>,
    pub linked_at: Option<DateTime<Utc>>,
    pub last_seen_at: Option<DateTime<Utc>>,
}

impl UsersRepository {
    // Why: a user may hold several federated mappings (one per IdP). The bridge
    // asks which identity this session came from, and the closest honest answer
    // is the most recently used one, which core lists first.
    pub async fn find_identity_envelope(
        &self,
        user_id: &UserId,
    ) -> Result<Option<IdentityEnvelope>, RepoError> {
        let Some(user) = self.core.users.find_by_id(user_id).await? else {
            return Ok(None);
        };
        let fed = self
            .core
            .users
            .list_federated_for_user(user_id)
            .await?
            .into_iter()
            .next();
        let (group_ids, project_ids) = self.list_scope_ids(user_id).await?;
        Ok(Some(IdentityEnvelope {
            user_id: user.id,
            username: user.name,
            email: user.email,
            display_name: user.display_name.or(user.full_name),
            status: user.status.as_str().to_owned(),
            email_verified: user.email_verified,
            roles: user.roles,
            group_ids,
            project_ids,
            created_at: user.created_at,
            idp_issuer: fed.as_ref().map(|f| f.issuer.clone()),
            external_sub: fed.as_ref().map(|f| f.external_sub.clone()),
            linked_at: fed.as_ref().map(|f| f.created_at),
            last_seen_at: fed.map(|f| f.last_seen_at),
        }))
    }
}
