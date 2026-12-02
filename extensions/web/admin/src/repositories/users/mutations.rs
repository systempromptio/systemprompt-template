//! User create, update, and delete.
//!
//! Neither door touches group or project membership: those are what the
//! directory says at SSO sign-in (see [`super::federated`]), never an operator
//! edit. An operator-created account has no project until it signs in.

use systemprompt::identifiers::{Email, UserId};
use systemprompt::users::{User, UserStatus};

use crate::repositories::{RepoError, UsersRepository};
use crate::types::{CreateUserRequest, UpdateUserRequest, UserSummary};

fn summary(user: User) -> UserSummary {
    UserSummary {
        display_name: Some(user.display_name.unwrap_or_else(|| user.name.clone())),
        email: Email::try_new(user.email).ok(),
        is_active: user.status == UserStatus::Active,
        last_active: Some(user.updated_at),
        user_id: user.id,
        roles: user.roles,
        total_events: 0,
        last_tool: None,
        custom_skills_count: 0,
        preferred_client: None,
        prompts: 0,
        sessions: 0,
        bytes: 0,
        logins: 0,
    }
}

fn status_of(name: &str) -> UserStatus {
    name.parse().unwrap_or(UserStatus::Active)
}

impl UsersRepository {
    // Why: an operator create of an email that already has an account updates
    // that account (display name, roles, status) rather than failing, so a
    // re-run of an onboarding script converges.
    pub async fn create_user(&self, req: &CreateUserRequest) -> Result<UserSummary, RepoError> {
        let users = &self.core.users;
        let user = match users.find_by_email(req.email.as_str()).await? {
            Some(existing) => existing,
            None => {
                users
                    .create(
                        req.email.as_str(),
                        req.email.as_str(),
                        None,
                        Some(&req.display_name),
                    )
                    .await?
            },
        };
        users
            .update_display_name(&user.id, &req.display_name)
            .await?;
        users.assign_roles(&user.id, &req.roles).await?;
        let status = status_of(req.status.as_deref().unwrap_or("active"));
        Ok(summary(users.update_status(&user.id, status).await?))
    }

    pub async fn update_user(
        &self,
        user_id: &UserId,
        req: &UpdateUserRequest,
    ) -> Result<Option<UserSummary>, RepoError> {
        let users = &self.core.users;
        let Some(mut user) = users.find_by_id(user_id).await? else {
            return Ok(None);
        };
        if let Some(name) = req.display_name.as_deref() {
            user = users.update_display_name(user_id, name).await?;
        }
        if let Some(email) = req.email.as_deref() {
            user = users.update_email(user_id, email).await?;
        }
        if let Some(active) = req.is_active {
            let status = if active {
                UserStatus::Active
            } else {
                UserStatus::Inactive
            };
            user = users.update_status(user_id, status).await?;
            if active {
                user = users.update_email_verified(user_id, true).await?;
            }
        }
        Ok(Some(summary(user)))
    }

    // Why: core's delete is a soft delete that also revokes the account's
    // sessions, keys and certificates; the row keeps its audit trail.
    pub async fn delete_user(&self, user_id: &UserId) -> Result<bool, RepoError> {
        Ok(self
            .core
            .users
            .bulk_delete(std::slice::from_ref(user_id))
            .await?
            > 0)
    }
}
