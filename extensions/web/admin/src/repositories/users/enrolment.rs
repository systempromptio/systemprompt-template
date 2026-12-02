//! Every credential one person's machines hold, in one list.
//!
//! A bridge session is a desktop bridge that has actually reported in, a
//! device certificate is a client key enrolled to a machine, and an API key is
//! a personal access token. Core revokes them separately, but an admin auditing
//! an account wants one list with one revoke button, so the union happens here.
//!
//! `kind` is what the revoke action dispatches on, so it is part of the row
//! rather than something the view infers from which field is populated.

use crate::repositories::{RepoError, UsersRepository};
use chrono::{DateTime, Utc};
use serde::Serialize;
use systemprompt::identifiers::UserId;

/// One credential a device holds, whatever kind it is.
#[derive(Debug, Clone, Serialize)]
pub struct UserDeviceRow {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub detail: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    // Why: whether the row can be revoked from the page at all. A bridge
    // session is telemetry, not a credential — ending it is done by revoking
    // the token it authenticated with, so the action column stays empty.
    pub revocable: bool,
}

impl UsersRepository {
    pub async fn list_user_devices(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<UserDeviceRow>, RepoError> {
        let one = std::slice::from_ref(user_id);
        let bridges = self.core.bridge_sessions.list(Some(one)).await?;
        let certs = self.core.users.list_device_certs_for_user(user_id).await?;
        let keys = self.core.users.list_api_keys_for_user(user_id).await?;
        let mut rows: Vec<UserDeviceRow> = bridges
            .into_iter()
            .map(|b| {
                let detail = [b.os.as_str(), b.bridge_version.as_str()]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · ");
                UserDeviceRow {
                    id: b.session_id.to_string(),
                    kind: "bridge".to_owned(),
                    label: b.hostname,
                    detail: (!detail.is_empty()).then_some(detail),
                    created_at: Some(b.started_at),
                    last_seen_at: Some(
                        b.last_activity_at
                            .map_or(b.last_heartbeat_at, |a| a.max(b.last_heartbeat_at)),
                    ),
                    revoked_at: None,
                    revocable: false,
                }
            })
            .chain(certs.into_iter().map(|c| UserDeviceRow {
                id: c.id.to_string(),
                kind: "cert".to_owned(),
                label: c.label,
                detail: Some(c.fingerprint),
                created_at: c.enrolled_at,
                last_seen_at: None,
                revoked_at: c.revoked_at,
                revocable: true,
            }))
            .chain(keys.into_iter().map(|k| UserDeviceRow {
                id: k.id.to_string(),
                kind: "pat".to_owned(),
                label: k.name,
                detail: Some(k.key_prefix),
                created_at: k.created_at,
                last_seen_at: k.last_used_at,
                revoked_at: k.revoked_at,
                revocable: true,
            }))
            .collect();
        rows.sort_by(|a, b| {
            a.revoked_at
                .is_some()
                .cmp(&b.revoked_at.is_some())
                .then_with(|| desc_nulls_last(a.last_seen_at, b.last_seen_at))
                .then_with(|| desc_nulls_last(a.created_at, b.created_at))
        });
        rows.truncate(200);
        Ok(rows)
    }

    // Why: the Usage tab's one non-gateway fact — what the AI traffic actually
    // produced. Twenty rows is a page's worth; the whole history belongs to the
    // sessions pages, which link out from here.
    pub async fn list_user_commits(
        &self,
        user_id: &UserId,
        limit: i64,
    ) -> Result<Vec<UserCommitRow>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"SELECT c.commit_hash AS "commit_hash!", c.message, c.branch,
                  COALESCE(c.files_changed, 0) AS "files_changed!",
                  COALESCE(c.insertions, 0) AS "insertions!",
                  COALESCE(c.deletions, 0) AS "deletions!",
                  c.committed_at AS "committed_at!"
             FROM user_commits c
            WHERE c.user_id = $1
            ORDER BY c.committed_at DESC
            LIMIT $2"#,
            user_id.as_str(),
            limit,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| UserCommitRow {
                commit_hash: row.commit_hash,
                message: row.message,
                branch: row.branch,
                files_changed: row.files_changed,
                insertions: row.insertions,
                deletions: row.deletions,
                committed_at: row.committed_at,
            })
            .collect())
    }
}

fn desc_nulls_last(a: Option<DateTime<Utc>>, b: Option<DateTime<Utc>>) -> std::cmp::Ordering {
    match (a, b) {
        (Some(a), Some(b)) => b.cmp(&a),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

/// A commit the bridge recorded against one person's work sessions.
#[derive(Debug, Clone, Serialize)]
pub struct UserCommitRow {
    pub commit_hash: String,
    pub message: String,
    pub branch: Option<String>,
    pub files_changed: i32,
    pub insertions: i32,
    pub deletions: i32,
    pub committed_at: DateTime<Utc>,
}
