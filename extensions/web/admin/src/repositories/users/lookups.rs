//! Single-purpose reads over the user store the console pages and handlers ask
//! for.

use std::collections::HashSet;

use systemprompt::identifiers::UserId;
use systemprompt::users::{UserRole, UserStatus};

use crate::repositories::{RepoError, UsersRepository, display_name};

#[derive(Debug, Clone)]
pub struct AddableUser {
    pub id: String,
    pub name: Option<String>,
    pub email: String,
}

impl UsersRepository {
    pub async fn find_roles(&self, user_id: &UserId) -> Result<Option<Vec<String>>, RepoError> {
        Ok(self.core.users.find_by_id(user_id).await?.map(|u| u.roles))
    }

    pub async fn exists(&self, user_id: &UserId) -> Result<bool, RepoError> {
        Ok(self.core.users.find_by_id(user_id).await?.is_some())
    }

    pub async fn get_active_user_ids(&self) -> Result<HashSet<String>, RepoError> {
        Ok(self
            .core
            .users
            .list_all()
            .await?
            .into_iter()
            .filter(|u| u.status == UserStatus::Active)
            .map(|u| u.id.to_string())
            .collect())
    }

    pub async fn list_addable_users(&self) -> Result<Vec<AddableUser>, RepoError> {
        let mut users: Vec<_> = self
            .core
            .users
            .list_all()
            .await?
            .into_iter()
            .filter(|u| !u.has_role(UserRole::Anonymous))
            .map(|u| AddableUser {
                name: Some(display_name(&u)),
                id: u.id.to_string(),
                email: u.email,
            })
            .collect();
        users.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(users)
    }
}
