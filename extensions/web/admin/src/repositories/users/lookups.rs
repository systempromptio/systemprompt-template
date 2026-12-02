//! Single-purpose reads over `users` the console pages and handlers ask for.

use std::collections::HashSet;

use systemprompt::identifiers::UserId;

use crate::repositories::UsersRepository;

#[derive(Debug, Clone)]
pub struct AddableUser {
    pub id: String,
    pub name: Option<String>,
    pub email: String,
}

impl UsersRepository {
    pub async fn find_roles(&self, user_id: &UserId) -> Result<Option<Vec<String>>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT roles AS "roles!: Vec<String>" FROM users WHERE id = $1"#,
            user_id.as_str()
        )
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn exists(&self, user_id: &UserId) -> Result<bool, sqlx::Error> {
        Ok(
            sqlx::query_scalar!("SELECT id FROM users WHERE id = $1", user_id.as_str())
                .fetch_optional(&self.pool)
                .await?
                .is_some(),
        )
    }

    pub async fn get_active_user_ids(&self) -> Result<HashSet<String>, sqlx::Error> {
        Ok(
            sqlx::query_scalar!(r#"SELECT id AS "id!" FROM users WHERE status = 'active'"#)
                .fetch_all(&self.pool)
                .await?
                .into_iter()
                .collect(),
        )
    }

    pub async fn list_addable_users(&self) -> Result<Vec<AddableUser>, sqlx::Error> {
        sqlx::query_as!(
            AddableUser,
            r#"SELECT id AS "id!",
                  COALESCE(display_name, full_name, name) AS "name?",
                  email AS "email!"
           FROM users
           WHERE NOT ('anonymous' = ANY(roles))
           ORDER BY COALESCE(display_name, full_name, name, id)"#
        )
        .fetch_all(&self.pool)
        .await
    }
}
