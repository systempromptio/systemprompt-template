//! Live runtime aggregates per user, for the control centre.

use chrono::{Duration, Utc};

use crate::repositories::{RepoError, UsersRepository};
use systemprompt::identifiers::UserId;

#[derive(sqlx::FromRow, Debug, Clone)]
pub struct UserRuntimeAggregate {
    pub user_id: UserId,
    pub connected_agents: i64,
    pub total_agents: i64,
    pub newest_device_seen_at: Option<chrono::DateTime<Utc>>,
    pub lifetime_tokens: i64,
}

impl UsersRepository {
    // Why: lint-ok: unused-pub — the internal fork still calls this.
    pub async fn get_user_runtime_detail(
        &self,
        user_id: &UserId,
    ) -> Result<UserRuntimeDetail, RepoError> {
        let sessions = self
            .core
            .bridge_sessions
            .list(Some(std::slice::from_ref(user_id)))
            .await?;
        let live_after = Utc::now() - Duration::minutes(5);
        let latest = sessions.first();
        Ok(UserRuntimeDetail {
            connected_agents: i64::try_from(
                sessions
                    .iter()
                    .filter(|s| s.last_heartbeat_at > live_after)
                    .count(),
            )
            .unwrap_or(i64::MAX),
            total_agents: 0,
            tokens_in: sessions.iter().map(|s| s.tokens_in_total).sum(),
            tokens_out: sessions.iter().map(|s| s.tokens_out_total).sum(),
            last_bridge_version: latest.map(|r| r.bridge_version.clone()),
            last_os: latest.map(|r| r.os.clone()),
            last_hostname: latest.map(|r| r.hostname.clone()),
            last_heartbeat_at: latest.map(|r| r.last_heartbeat_at),
        })
    }
}

#[derive(sqlx::FromRow, Debug, Clone)]
pub struct UserRuntimeDetail {
    pub connected_agents: i64,
    pub total_agents: i64,
    pub tokens_in: i64,
    pub tokens_out: i64,
    pub last_bridge_version: Option<String>,
    pub last_os: Option<String>,
    pub last_hostname: Option<String>,
    pub last_heartbeat_at: Option<chrono::DateTime<Utc>>,
}
