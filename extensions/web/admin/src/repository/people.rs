//! The people the admin plane names: core's users read through the bundle,
//! filtered to real accounts and keyed or ordered for display.

use std::collections::HashMap;

use systemprompt::identifiers::UserId;
use systemprompt::models::auth::UserRole;
use systemprompt::users::User;

use super::{CoreRepositories, RepoError};

// Why: a membership listing names only people the user store still holds,
// ordered by display name (unnamed last), then id.
pub(crate) async fn attach_member_identity<T>(
    core: &CoreRepositories,
    rows: &mut Vec<T>,
    id: impl Fn(&T) -> &UserId,
    fill: impl Fn(&mut T, &User),
) -> Result<(), RepoError> {
    let ids: Vec<UserId> = rows.iter().map(|r| id(r).clone()).collect();
    let users = core.users_by_id(&ids).await?;
    rows.retain(|r| users.contains_key(id(r)));
    for row in rows.iter_mut() {
        if let Some(user) = users.get(id(row)) {
            fill(row, user);
        }
    }
    rows.sort_by(|a, b| {
        let name = |r: &T| users.get(id(r)).and_then(|u| u.display_name.clone());
        match (name(a), name(b)) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
        .then_with(|| id(a).as_str().cmp(id(b).as_str()))
    });
    Ok(())
}

#[must_use]
pub fn display_name(user: &User) -> String {
    user.display_name
        .clone()
        .or_else(|| user.full_name.clone())
        .unwrap_or_else(|| user.name.clone())
}

impl CoreRepositories {
    // Why: core admits its estate-wide user reads only on an
    // `AdminAuthority`. The console authorises them with its own tiered
    // `UserContext` gate (ROLES_CONSOLE for reads, ROLES_MANAGE for writes);
    // core's `AdminPrincipal` is stamped only by core's JWT authenticator, so
    // the console session never carries one. Every caller must stay behind
    // those gates.
    pub(crate) async fn roster(&self) -> Result<Vec<User>, RepoError> {
        Ok(self.admin_reads.list_all(&self.console_authority).await?)
    }

    pub async fn users_by_id(&self, ids: &[UserId]) -> Result<HashMap<UserId, User>, RepoError> {
        Ok(self
            .users
            .find_by_ids(ids)
            .await?
            .into_iter()
            .map(|u| (u.id.clone(), u))
            .collect())
    }

    // Why: the people the console lists: core's non-deleted, non-anonymous users,
    // less the placeholder accounts anonymous sessions mint.
    pub async fn people(&self) -> Result<HashMap<UserId, User>, RepoError> {
        Ok(self
            .roster()
            .await?
            .into_iter()
            .filter(|u| !u.email.ends_with("@anonymous.local"))
            .map(|u| (u.id.clone(), u))
            .collect())
    }

    // Why: `user_groups_of` derives `unassigned` from the people passed in,
    // because core owns the users table: its non-anonymous users, or those of
    // `among` that are.
    pub async fn person_ids(&self, among: Option<&[UserId]>) -> Result<Vec<String>, RepoError> {
        let users = match among {
            Some(ids) => self.users.find_by_ids(ids).await?,
            None => self.roster().await?,
        };
        Ok(users
            .into_iter()
            .filter(|u| !u.has_role(UserRole::Anonymous))
            .map(|u| u.id.to_string())
            .collect())
    }

    pub async fn user_names(&self, ids: &[UserId]) -> Result<HashMap<UserId, String>, RepoError> {
        Ok(self
            .users
            .find_by_ids(ids)
            .await?
            .into_iter()
            .map(|u| (u.id, u.name))
            .collect())
    }

    pub async fn display_names(
        &self,
        ids: &[UserId],
    ) -> Result<HashMap<UserId, String>, RepoError> {
        Ok(self
            .users
            .find_by_ids(ids)
            .await?
            .iter()
            .map(|u| (u.id.clone(), display_name(u)))
            .collect())
    }
}
