//! The fleet totals the page shows before any tab is chosen.
//!
//! None of these tiles carries a period-on-period delta, and none can. A
//! bridge session keeps only its latest heartbeat, so the ledger records what
//! is alive now and nothing about what was alive a week ago; heartbeats
//! falling inside the previous window count the bridges that went quiet
//! during it, not the bridges that were running.

use std::collections::HashSet;

use chrono::{Duration, Utc};

use super::STALE_AFTER_DAYS;
use crate::repositories::{DevicesRepository, RepoError};

#[derive(Debug, Clone, Copy, Default)]
pub struct FleetStats {
    pub bridges_total: i64,
    pub bridges_active: i64,
    pub bridges_stale: i64,
    pub versions: i64,
    pub pats_active: i64,
    pub pats_total: i64,
    pub certs_active: i64,
    pub certs_total: i64,
    pub links_pending: i64,
    pub links_expired: i64,
}

fn count(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

impl DevicesRepository {
    pub async fn get_fleet_stats(&self) -> Result<FleetStats, RepoError> {
        let now = Utc::now();
        let cutoff = now - Duration::days(STALE_AFTER_DAYS);
        let bridges = self.core.bridge_sessions.list(None).await?;
        let active = count(
            bridges
                .iter()
                .filter(|b| b.last_heartbeat_at >= cutoff)
                .count(),
        );
        let versions: HashSet<&str> = bridges.iter().map(|b| b.bridge_version.as_str()).collect();
        let pats = self.core.users.list_api_key_holders().await?;
        let certs = self.core.users.list_device_cert_holders().await?;
        let links = self.core.oauth.list_pending_exchange_codes(None).await?;
        let pats_total: i64 = pats.iter().map(|h| h.total).sum();
        let certs_total: i64 = certs.iter().map(|h| h.total).sum();
        Ok(FleetStats {
            bridges_total: count(bridges.len()),
            bridges_active: active,
            bridges_stale: count(bridges.len()) - active,
            versions: count(versions.len()),
            pats_active: pats_total - pats.iter().map(|h| h.revoked).sum::<i64>(),
            pats_total,
            certs_active: certs_total - certs.iter().map(|h| h.revoked).sum::<i64>(),
            certs_total,
            links_pending: count(links.len()),
            links_expired: count(links.iter().filter(|l| l.expires_at < now).count()),
        })
    }
}
