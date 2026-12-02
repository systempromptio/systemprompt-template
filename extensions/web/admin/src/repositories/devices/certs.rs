//! Device certificates: the long-lived key a bridge installation presents.
//!
//! A certificate outlives the session it was enrolled for, so revoking one is
//! the only act that actually removes a machine from the estate — a bridge
//! session merely stops beating. The fingerprint is shown in full because it
//! is the identifier an operator matches against the machine in front of them,
//! and it is not a secret. Read per person, like the tokens: a page of
//! holders, then the certificates of the holders on that page.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use systemprompt::identifiers::{DeviceCertId, UserId};

use super::pats::{CredentialQuery, holder_admits, state_admits};
use super::{sort_page, user_ids};
use crate::repositories::{DevicesRepository, RepoError};

#[derive(Debug, Clone)]
pub struct FleetCertRow {
    pub id: String,
    pub user_id: UserId,
    pub label: String,
    pub fingerprint: String,
    pub enrolled_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    // Why: the window from `user_device_cert_validity`; None is open-ended.
    pub valid_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct CertUserRow {
    pub user_id: UserId,
    pub user_name: String,
    pub total: i64,
    pub active: i64,
    pub latest_enrolled_at: DateTime<Utc>,
}

impl DevicesRepository {
    pub async fn list_device_cert_users_paged(
        &self,
        query: CredentialQuery<'_>,
    ) -> Result<(Vec<CertUserRow>, i64), RepoError> {
        let holders: Vec<_> = self
            .core
            .users
            .list_device_cert_holders()
            .await?
            .into_iter()
            .filter(|h| holder_admits(query.state, h))
            .collect();
        let ids: Vec<UserId> = holders.iter().map(|h| h.user_id.clone()).collect();
        let names = self.core.user_names(&ids).await?;
        let rows: Vec<CertUserRow> = holders
            .into_iter()
            .filter_map(|h| {
                Some(CertUserRow {
                    user_name: names.get(&h.user_id)?.clone(),
                    user_id: h.user_id,
                    total: h.total,
                    active: h.active,
                    latest_enrolled_at: h.newest_at,
                })
            })
            .collect();
        Ok(sort_page(
            rows,
            |r| Some(r.latest_enrolled_at),
            |r| &r.user_id,
            query.dir != "asc",
            (query.limit, query.offset),
        ))
    }

    pub async fn list_device_certs_for_users(
        &self,
        user_ids_in: &[String],
        state: &str,
    ) -> Result<Vec<FleetCertRow>, RepoError> {
        let certs = self
            .core
            .users
            .list_device_certs_for_users(&user_ids(user_ids_in))
            .await?;
        let ids: Vec<String> = certs.iter().map(|c| c.id.to_string()).collect();
        let windows: HashMap<String, DateTime<Utc>> = sqlx::query!(
            r#"SELECT device_id AS "device_id!", valid_until AS "valid_until!"
                 FROM user_device_cert_validity WHERE device_id = ANY($1::TEXT[])"#,
            &ids,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.device_id, r.valid_until))
        .collect();
        Ok(certs
            .into_iter()
            .filter(|c| state_admits(state, c.revoked_at))
            .map(|c| FleetCertRow {
                valid_until: windows.get(c.id.as_str()).copied(),
                id: c.id.to_string(),
                user_id: c.user_id,
                label: c.label,
                fingerprint: c.fingerprint,
                enrolled_at: c.enrolled_at.unwrap_or_default(),
                revoked_at: c.revoked_at,
            })
            .collect())
    }

    pub async fn revoke_any_device_cert(&self, id: &str) -> Result<bool, RepoError> {
        Ok(self
            .core
            .users
            .revoke_device_certs(&[DeviceCertId::new(id)])
            .await?
            > 0)
    }

    // Why: the window is a side row because `user_device_certs` is core's table.
    // It binds through the hourly sweep (`revoke_expired_device_certs`), which
    // stamps `revoked_at` — the column core's device gate actually reads. Only a
    // live certificate takes a window; a revoked one has nothing left to bound.
    pub async fn set_device_cert_validity(
        &self,
        id: &str,
        valid_until: Option<DateTime<Utc>>,
    ) -> Result<bool, RepoError> {
        let live = self
            .core
            .users
            .find_device_cert(&DeviceCertId::new(id))
            .await?
            .is_some_and(|c| c.is_active());
        if !live {
            return Ok(false);
        }
        match valid_until {
            Some(until) => {
                sqlx::query!(
                    "INSERT INTO user_device_cert_validity (device_id, valid_until) VALUES ($1, $2)
                 ON CONFLICT (device_id) DO UPDATE
                    SET valid_until = EXCLUDED.valid_until, updated_at = NOW()",
                    id,
                    until
                )
                .execute(&self.pool)
                .await?;
            },
            None => {
                sqlx::query!(
                    "DELETE FROM user_device_cert_validity WHERE device_id = $1",
                    id
                )
                .execute(&self.pool)
                .await?;
            },
        }
        Ok(true)
    }

    pub async fn revoke_expired_device_certs(&self) -> Result<u64, RepoError> {
        let expired: Vec<DeviceCertId> = sqlx::query_scalar!(
            r#"SELECT device_id AS "device_id!" FROM user_device_cert_validity
                WHERE valid_until <= CURRENT_TIMESTAMP"#
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(DeviceCertId::new)
        .collect();
        if expired.is_empty() {
            return Ok(0);
        }
        Ok(self.core.users.revoke_device_certs(&expired).await?)
    }
}
