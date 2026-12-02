//! Lookup of the user behind a bridge credential.

use crate::repositories::{BridgeRepository, RepoError};
use systemprompt::identifiers::UserId;

#[derive(Debug, Clone)]
pub struct BridgeIdentityRow {
    pub id: String,
    pub name: String,
    pub email: String,
    pub display_name: Option<String>,
    pub roles: Vec<String>,
}

impl BridgeRepository {
    pub async fn find_bridge_user(
        &self,
        user_id: &UserId,
    ) -> Result<Option<BridgeIdentityRow>, RepoError> {
        Ok(self
            .core
            .users
            .find_by_id(user_id)
            .await?
            .map(|u| BridgeIdentityRow {
                id: u.id.to_string(),
                name: u.name,
                email: u.email,
                display_name: u.display_name,
                roles: u.roles,
            }))
    }
}
