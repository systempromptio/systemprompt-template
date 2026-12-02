//! Who holds a role, and how much they used the platform holding it.
//!
//! One row per person, carrying every known role they hold. The manual
//! subset is the same distinction `users::roles` draws: a role with a
//! `user_manual_roles` row was granted by hand and can be revoked on the roles
//! page, and one without comes from the directory and cannot.

use std::collections::HashMap;

use crate::repositories::{RepoError, RolesRepository, display_name};
use systemprompt::identifiers::{Email, UserId};
use systemprompt::users::UserStatus;

/// One person and the roles they hold.
#[derive(Debug, Clone)]
pub struct RoleHolderRow {
    pub user_id: UserId,
    pub display_name: Option<String>,
    pub email: Option<Email>,
    pub is_active: bool,
    pub roles: Vec<String>,
    pub manual_roles: Vec<String>,
    #[cfg(feature = "gateway")]
    pub requests_30d: i64,
    #[cfg(feature = "gateway")]
    pub cost_30d_microdollars: i64,
}

impl RolesRepository {
    // Why: the caller passes the role vocabulary rather than the query hardcoding
    // it, because `users.roles` is a free-text array an older release may have
    // written into and a stale value must not invent a role card.
    pub async fn list_role_holders(
        &self,
        roles: &[String],
        limit: i64,
    ) -> Result<Vec<RoleHolderRow>, RepoError> {
        let mut holders: Vec<_> = self
            .core
            .users
            .list_all()
            .await?
            .into_iter()
            .filter(|u| u.roles.iter().any(|r| roles.contains(r)))
            .collect();
        holders.sort_by_key(|u| u.email.to_lowercase());
        holders.truncate(usize::try_from(limit).unwrap_or(0));
        let ids: Vec<String> = holders.iter().map(|u| u.id.to_string()).collect();
        let manual: HashMap<String, Vec<String>> = sqlx::query!(
            r#"SELECT user_id AS "user_id!", array_agg(role ORDER BY role) AS "roles!: Vec<String>"
                 FROM user_manual_roles WHERE user_id = ANY($1) GROUP BY user_id"#,
            &ids,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.user_id, r.roles))
        .collect();
        let rows: Vec<RoleHolderRow> = holders
            .into_iter()
            .map(|u| {
                let mut held: Vec<String> = u
                    .roles
                    .iter()
                    .filter(|r| roles.contains(r))
                    .cloned()
                    .collect();
                held.sort();
                let manual_roles = manual
                    .get(u.id.as_str())
                    .map(|m| held.iter().filter(|r| m.contains(r)).cloned().collect())
                    .unwrap_or_default();
                RoleHolderRow {
                    display_name: Some(display_name(&u)),
                    email: Email::try_new(u.email.clone()).ok(),
                    is_active: u.status == UserStatus::Active,
                    user_id: u.id,
                    roles: held,
                    manual_roles,
                    #[cfg(feature = "gateway")]
                    requests_30d: 0,
                    #[cfg(feature = "gateway")]
                    cost_30d_microdollars: 0,
                }
            })
            .collect();
        #[cfg(feature = "gateway")]
        let rows = {
            let spend = self
                .list_spend_30d(&rows.iter().map(|r| r.user_id.clone()).collect::<Vec<_>>())
                .await?;
            rows.into_iter()
                .map(|r| {
                    let (requests_30d, cost_30d_microdollars) =
                        spend.get(r.user_id.as_str()).copied().unwrap_or_default();
                    RoleHolderRow {
                        requests_30d,
                        cost_30d_microdollars,
                        ..r
                    }
                })
                .collect()
        };
        Ok(rows)
    }

    // Why: the gateway member's thirty-day requests and cost per holder, keyed by
    // the ids the holder read returned. A holder with no request has spent nothing.
    #[cfg(feature = "gateway")]
    async fn list_spend_30d(
        &self,
        ids: &[UserId],
    ) -> Result<HashMap<String, (i64, i64)>, RepoError> {
        use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
        let filter = AiRequestFilter {
            since: Some(chrono::Utc::now() - chrono::Duration::days(30)),
            user_ids: Some(ids.to_vec()),
            ..AiRequestFilter::default()
        };
        Ok(self
            .core
            .requests
            .aggregate(&filter, Some(AiRequestDimension::User), None, 100_000)
            .await?
            .into_iter()
            .map(|g| (g.key, (g.requests, g.cost_microdollars)))
            .collect())
    }
}
