//! Resolves access scope and roles from the account's current status and
//! stored roles.

use crate::repositories::AdminRepositories;
use systemprompt::governance::policy::AccessScope;
use systemprompt::identifiers::UserId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountStanding {
    pub scope: AccessScope,
    pub roles: Vec<String>,
}

pub async fn account_standing(
    repos: &AdminRepositories,
    user_id: &UserId,
) -> Result<AccountStanding, crate::repositories::RepoError> {
    let identity = repos
        .users
        .find_identity_envelope(user_id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
    if identity.status != "active" {
        return Ok(AccountStanding {
            scope: AccessScope::Unknown,
            roles: Vec::new(),
        });
    }
    let scope = if crate::types::roles_grant_manage(&identity.roles) {
        AccessScope::Admin
    } else {
        AccessScope::User
    };
    Ok(AccountStanding {
        scope,
        roles: identity.roles,
    })
}

pub async fn account_scope(
    repos: &AdminRepositories,
    user_id: &UserId,
) -> Result<AccessScope, crate::repositories::RepoError> {
    account_standing(repos, user_id)
        .await
        .map(|standing| standing.scope)
}
