//! Lookup of the user behind a bridge credential.

use crate::repositories::BridgeRepository;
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
    ) -> Result<Option<BridgeIdentityRow>, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT id, name, email, display_name,
                  COALESCE(roles, '{}') as "roles!: Vec<String>"
           FROM users WHERE id = $1"#,
            user_id.as_str(),
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| BridgeIdentityRow {
            id: r.id,
            name: r.name,
            email: r.email,
            display_name: r.display_name,
            roles: r.roles,
        }))
    }
}
