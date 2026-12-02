//! Server-owned connection metadata, generations and device-visible revisions.

use crate::repositories::{RepoError, UsersRepository};
use chrono::{DateTime, Utc};
use sqlx::{Postgres, Transaction};
use systemprompt::identifiers::{SessionId, UserId};
use systemprompt::users::UserStatus;

#[derive(Debug, Clone)]
pub struct ProviderConnection {
    pub provider: String,
    pub status: String,
    pub auth_method: Option<String>,
    pub account_id: Option<String>,
    pub account_name: Option<String>,
    pub resource_id: Option<String>,
    pub resource_name: Option<String>,
    pub error_code: Option<String>,
    pub verified_at: Option<DateTime<Utc>>,
    pub generation: i64,
    pub revision: i64,
}

impl UsersRepository {
    pub async fn list_accounts(
        &self,
        user: &UserId,
    ) -> Result<Vec<ProviderConnection>, sqlx::Error> {
        sqlx::query_as!(
            ProviderConnection,
            "SELECT provider, status, auth_method, account_id, account_name,
        resource_id, resource_name, error_code, verified_at, generation, revision
        FROM mcp_connector_accounts WHERE user_id = $1 ORDER BY provider",
            user.as_str()
        )
        .fetch_all(&self.pool)
        .await
    }

    // Why: Session revocation is checked against the primary database on every
    // action; UI polling and JWT expiry are never the revocation enforcement
    // mechanism.
    pub async fn is_live_session(&self, user: &UserId, session: &str) -> Result<bool, RepoError> {
        let owned = self
            .core
            .sessions
            .find_active_by_id(&SessionId::new(session))
            .await?
            .is_some_and(|s| s.user_id.as_ref() == Some(user));
        if !owned {
            return Ok(false);
        }
        Ok(self
            .core
            .users
            .find_by_id(user)
            .await?
            .is_some_and(|u| u.status == UserStatus::Active))
    }
}

// Why: All mutations take this lock before touching credentials, including
// disconnect and callbacks. A callback cannot resurrect a connection
// disconnected in flight.
pub async fn get_locked_account(
    tx: &mut Transaction<'_, Postgres>,
    user: &UserId,
    provider: &str,
) -> Result<ProviderConnection, sqlx::Error> {
    sqlx::query!(
        "INSERT INTO mcp_connector_accounts (user_id, provider) VALUES ($1, $2)
        ON CONFLICT DO NOTHING",
        user.as_str(),
        provider
    )
    .execute(&mut **tx)
    .await?;
    sqlx::query_as!(
        ProviderConnection,
        "SELECT provider, status, auth_method, account_id, account_name,
        resource_id, resource_name, error_code, verified_at, generation, revision
        FROM mcp_connector_accounts WHERE user_id = $1 AND provider = $2 FOR UPDATE",
        user.as_str(),
        provider
    )
    .fetch_one(&mut **tx)
    .await
}

pub async fn update_account(
    tx: &mut Transaction<'_, Postgres>,
    user: &UserId,
    row: &ProviderConnection,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE mcp_connector_accounts SET status = $3, auth_method = $4,
        account_id = $5, account_name = $6, resource_id = $7, resource_name = $8,
        error_code = $9, verified_at = $10, generation = $11,
        revision = nextval('mcp_connector_revision') WHERE user_id = $1 AND provider = $2",
        user.as_str(),
        row.provider,
        row.status,
        row.auth_method,
        row.account_id,
        row.account_name,
        row.resource_id,
        row.resource_name,
        row.error_code,
        row.verified_at,
        row.generation
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn delete_pending(
    tx: &mut Transaction<'_, Postgres>,
    user: &UserId,
    provider: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM mcp_connector_oauth_states WHERE user_id = $1 AND provider = $2",
        user.as_str(),
        provider
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}


// Why: one statement for every user on the provider, not a per-user loop —
// a re-created upstream app invalidates everyone at once and the profile page
// must tell them all before any tool call discovers it.
pub async fn reprovision_provider(
    tx: &mut Transaction<'_, Postgres>,
    provider: &str,
    error_code: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE mcp_connector_accounts SET status = 'reconnect_required', error_code = $2,
        verified_at = NULL, generation = generation + 1,
        revision = nextval('mcp_connector_revision') WHERE provider = $1",
        provider,
        error_code
    )
    .execute(&mut **tx)
    .await?;
    Ok(result.rows_affected())
}

pub async fn delete_all_pending(
    tx: &mut Transaction<'_, Postgres>,
    provider: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM mcp_connector_oauth_states WHERE provider = $1",
        provider
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
