//! Encrypted hosted MCP grants and single-use, user-bound consent state.

use crate::repositories::UsersRepository;
use chrono::{DateTime, Utc};
use sqlx::{Postgres, Transaction};
use systemprompt::identifiers::UserId;

#[derive(Debug)]
pub struct EncryptedGrant {
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
}

pub async fn store(
    tx: &mut Transaction<'_, Postgres>,
    user: &UserId,
    provider: &str,
    grant: &EncryptedGrant,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO mcp_connector_credentials (user_id, provider, ciphertext, nonce) \
         VALUES ($1, $2, $3, $4) ON CONFLICT (user_id, provider) DO UPDATE SET \
         ciphertext = EXCLUDED.ciphertext, nonce = EXCLUDED.nonce, updated_at = NOW()",
        user.as_str(),
        provider,
        &grant.ciphertext,
        &grant.nonce,
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

#[derive(Debug)]
pub struct LockedGrant {
    pub grant: EncryptedGrant,
    pub updated_at: DateTime<Utc>,
}

pub async fn lock(
    tx: &mut Transaction<'_, Postgres>,
    user: &UserId,
    provider: &str,
) -> Result<Option<LockedGrant>, sqlx::Error> {
    let row = sqlx::query!(
        "SELECT ciphertext, nonce, updated_at FROM mcp_connector_credentials \
         WHERE user_id = $1 AND provider = $2 FOR UPDATE",
        user.as_str(),
        provider,
    )
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.map(|row| LockedGrant {
        grant: EncryptedGrant {
            ciphertext: row.ciphertext,
            nonce: row.nonce,
        },
        updated_at: row.updated_at,
    }))
}

pub async fn delete(
    tx: &mut Transaction<'_, Postgres>,
    user: &UserId,
    provider: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM mcp_connector_credentials WHERE user_id = $1 AND provider = $2",
        user.as_str(),
        provider
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

impl UsersRepository {
    pub async fn save_state(
        &self,
        user: &UserId,
        provider: &str,
        state: &str,
        grant: &EncryptedGrant,
    ) -> Result<(), sqlx::Error> {
        // Why: Expired consent attempts hold encrypted transient client credentials.
        sqlx::query!("DELETE FROM mcp_connector_oauth_states WHERE expires_at <= NOW()")
            .execute(&self.pool)
            .await?;
        sqlx::query!(
            "INSERT INTO mcp_connector_oauth_states (state, user_id, provider, ciphertext, nonce) \
         VALUES ($1, $2, $3, $4, $5)",
            state,
            user.as_str(),
            provider,
            &grant.ciphertext,
            &grant.nonce,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn consume_state(
        &self,
        user: &UserId,
        provider: &str,
        state: &str,
    ) -> Result<Option<EncryptedGrant>, sqlx::Error> {
        // Why: DELETE RETURNING makes callback replay impossible across processes.
        sqlx::query_as!(
            EncryptedGrant,
            "DELETE FROM mcp_connector_oauth_states \
         WHERE state = $1 AND user_id = $2 AND provider = $3 AND expires_at > NOW() \
         RETURNING ciphertext, nonce",
            state,
            user.as_str(),
            provider,
        )
        .fetch_optional(&self.pool)
        .await
    }
}


pub async fn delete_all_for_provider(
    tx: &mut Transaction<'_, Postgres>,
    provider: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM mcp_connector_credentials WHERE provider = $1",
        provider
    )
    .execute(&mut **tx)
    .await?;
    Ok(result.rows_affected())
}
