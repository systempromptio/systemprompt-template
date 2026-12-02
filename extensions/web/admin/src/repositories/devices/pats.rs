//! Personal access tokens, read for the whole estate rather than one account.
//!
//! Only the prefix is stored in a form that can be shown, which is the point:
//! the listing identifies a credential well enough to revoke it and not well
//! enough to use it. A row's state is derived from two nullable timestamps —
//! revoked beats expired, because a revoked token that later passes its expiry
//! is still revoked and reporting it otherwise would suggest it lapsed on its
//! own.
//!
//! The page is read per person: a page of holders with their counts, then the
//! tokens of the holders on that page. One person with four tokens is one
//! row that opens, not four rows that repeat a name.

use chrono::{DateTime, Utc};
use systemprompt::identifiers::{ApiKeyId, UserId};
use systemprompt::users::CredentialHolder;

use super::{sort_page, user_ids};
use crate::repositories::{DevicesRepository, RepoError};

#[derive(Debug, Clone)]
pub struct FleetApiKeyRow {
    pub id: String,
    pub user_id: UserId,
    pub name: String,
    pub key_prefix: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct ApiKeyUserRow {
    pub user_id: UserId,
    pub user_name: String,
    pub total: i64,
    pub active: i64,
    pub newest_created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub next_expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy)]
pub struct CredentialQuery<'a> {
    // Why: `all`, `active` or `revoked`, straight from the query string.
    pub state: &'a str,
    pub sort: &'a str,
    pub dir: &'a str,
    pub limit: i64,
    pub offset: i64,
}

pub(super) fn state_admits(state: &str, revoked_at: Option<DateTime<Utc>>) -> bool {
    match state {
        "active" => revoked_at.is_none(),
        "revoked" => revoked_at.is_some(),
        _ => true,
    }
}

pub(super) fn holder_admits(state: &str, holder: &CredentialHolder) -> bool {
    match state {
        "active" => holder.total > holder.revoked,
        "revoked" => holder.revoked > 0,
        _ => true,
    }
}

impl DevicesRepository {
    pub async fn list_api_key_users_paged(
        &self,
        query: CredentialQuery<'_>,
    ) -> Result<(Vec<ApiKeyUserRow>, i64), RepoError> {
        let holders: Vec<_> = self
            .core
            .users
            .list_api_key_holders()
            .await?
            .into_iter()
            .filter(|h| holder_admits(query.state, h))
            .collect();
        let ids: Vec<UserId> = holders.iter().map(|h| h.user_id.clone()).collect();
        let names = self.core.user_names(&ids).await?;
        let rows: Vec<ApiKeyUserRow> = holders
            .into_iter()
            .filter_map(|h| {
                Some(ApiKeyUserRow {
                    user_name: names.get(&h.user_id)?.clone(),
                    user_id: h.user_id,
                    total: h.total,
                    active: h.active,
                    newest_created_at: h.newest_at,
                    last_used_at: h.last_used_at,
                    next_expires_at: h.next_expires_at,
                })
            })
            .collect();
        let key = |r: &ApiKeyUserRow| match query.sort {
            "used" => r.last_used_at,
            "expires" => r.next_expires_at,
            _ => Some(r.newest_created_at),
        };
        Ok(sort_page(
            rows,
            key,
            |r| &r.user_id,
            query.dir != "asc",
            (query.limit, query.offset),
        ))
    }

    pub async fn list_api_keys_for_users(
        &self,
        user_ids_in: &[String],
        state: &str,
    ) -> Result<Vec<FleetApiKeyRow>, RepoError> {
        Ok(self
            .core
            .users
            .list_api_keys_for_users(&user_ids(user_ids_in))
            .await?
            .into_iter()
            .filter(|k| state_admits(state, k.revoked_at))
            .map(|k| FleetApiKeyRow {
                id: k.id.to_string(),
                user_id: k.user_id,
                name: k.name,
                key_prefix: k.key_prefix,
                created_at: k.created_at.unwrap_or_default(),
                last_used_at: k.last_used_at,
                expires_at: k.expires_at,
                revoked_at: k.revoked_at,
            })
            .collect())
    }

    // Why: an admin revoking someone else's token carries no owner in the
    // predicate. The route that reaches it is gated on the admin roles, which
    // is where that authority is granted and the only place it is.
    pub async fn revoke_any_api_key(&self, id: &str) -> Result<bool, RepoError> {
        Ok(self
            .core
            .users
            .revoke_api_keys(&[ApiKeyId::new(id)])
            .await?
            > 0)
    }
}
