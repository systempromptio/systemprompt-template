//! Bridge sessions, read as people and the machines they run.
//!
//! A session is never deleted, only left to go quiet, and every restart of a
//! desktop client writes a new one. Listed raw, the ledger is a restart log:
//! one person six times, one laptop three times. So the fleet is read in two
//! steps — a page of people with their totals, then one row per machine for
//! the people on that page, each machine represented by its most recent
//! session and carrying the count of the sessions folded beneath it.

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use systemprompt::identifiers::UserId;
use systemprompt::oauth::repository::BridgeSessionRow;

use super::{STALE_AFTER_DAYS, sort_page, user_ids};
use crate::repositories::{DevicesRepository, RepoError};

#[derive(Debug, Clone)]
pub struct BridgeUserSessionsRow {
    pub user_id: UserId,
    pub user_name: String,
    pub hosts: i64,
    pub sessions: i64,
    pub latest_version: String,
    pub first_started_at: DateTime<Utc>,
    pub last_heartbeat_at: DateTime<Utc>,
    pub forwarded_total: i64,
    pub tokens_total: i64,
    pub any_active: bool,
}

#[derive(Debug, Clone)]
pub struct BridgeHostRow {
    pub user_id: UserId,
    pub hostname: String,
    pub os: String,
    pub bridge_version: String,
    pub started_at: DateTime<Utc>,
    pub last_heartbeat_at: DateTime<Utc>,
    pub forwarded_total: i64,
    pub tokens_total: i64,
    pub session_count: i64,
    pub is_stale: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct SessionQuery<'a> {
    pub stale_only: bool,
    pub sort: &'a str,
    pub dir: &'a str,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Clone)]
pub struct VersionCount {
    pub bridge_version: String,
    pub devices: i64,
}

fn stale_cutoff() -> DateTime<Utc> {
    Utc::now() - Duration::days(STALE_AFTER_DAYS)
}

const fn tokens(s: &BridgeSessionRow) -> i64 {
    s.tokens_in_total + s.tokens_out_total
}

// Why: one row per machine, not per session. The machine's identity is the
// most recent session's (version, OS, heartbeat), because that is the state
// the bridge is in now; the totals are summed over every session, because a
// restart does not un-forward the requests that went before it. Core lists
// newest heartbeat first, so the first session seen per machine is its latest.
fn fold_hosts(sessions: Vec<BridgeSessionRow>, cutoff: DateTime<Utc>) -> Vec<BridgeHostRow> {
    let mut hosts: Vec<BridgeHostRow> = Vec::new();
    let mut index: HashMap<(UserId, String), usize> = HashMap::new();
    for s in sessions {
        let key = (s.user_id.clone(), s.hostname.clone());
        if let Some(&i) = index.get(&key) {
            let host = &mut hosts[i];
            host.forwarded_total += s.forwarded_total;
            host.tokens_total += tokens(&s);
            host.session_count += 1;
            continue;
        }
        index.insert(key, hosts.len());
        hosts.push(BridgeHostRow {
            is_stale: s.last_heartbeat_at < cutoff,
            tokens_total: tokens(&s),
            user_id: s.user_id,
            hostname: s.hostname,
            os: s.os,
            bridge_version: s.bridge_version,
            started_at: s.started_at,
            last_heartbeat_at: s.last_heartbeat_at,
            forwarded_total: s.forwarded_total,
            session_count: 1,
        });
    }
    hosts
}

impl DevicesRepository {
    pub async fn list_bridge_users_paged(
        &self,
        query: SessionQuery<'_>,
    ) -> Result<(Vec<BridgeUserSessionsRow>, i64), RepoError> {
        let cutoff = stale_cutoff();
        let mut by_user: HashMap<UserId, (BridgeUserSessionsRow, Vec<String>)> = HashMap::new();
        for s in self.core.bridge_sessions.list(None).await? {
            if query.stale_only && s.last_heartbeat_at >= cutoff {
                continue;
            }
            let (row, hosts) = by_user.entry(s.user_id.clone()).or_insert_with(|| {
                (
                    BridgeUserSessionsRow {
                        user_id: s.user_id.clone(),
                        user_name: String::new(),
                        hosts: 0,
                        sessions: 0,
                        latest_version: s.bridge_version.clone(),
                        first_started_at: s.started_at,
                        last_heartbeat_at: s.last_heartbeat_at,
                        forwarded_total: 0,
                        tokens_total: 0,
                        any_active: false,
                    },
                    Vec::new(),
                )
            });
            if !hosts.contains(&s.hostname) {
                hosts.push(s.hostname.clone());
            }
            row.sessions += 1;
            row.latest_version = row.latest_version.clone().max(s.bridge_version.clone());
            row.first_started_at = row.first_started_at.min(s.started_at);
            row.last_heartbeat_at = row.last_heartbeat_at.max(s.last_heartbeat_at);
            row.forwarded_total += s.forwarded_total;
            row.tokens_total += tokens(&s);
            row.any_active |= s.last_heartbeat_at >= cutoff;
        }
        let ids: Vec<UserId> = by_user.keys().cloned().collect();
        let names = self.core.user_names(&ids).await?;
        let rows: Vec<BridgeUserSessionsRow> = by_user
            .into_values()
            .filter_map(|(mut row, hosts)| {
                row.user_name.clone_from(names.get(&row.user_id)?);
                row.hosts = i64::try_from(hosts.len()).unwrap_or(i64::MAX);
                Some(row)
            })
            .collect();
        let desc = query.dir != "asc";
        if query.sort == "version" {
            return Ok(sort_page(
                rows,
                |r| Some(r.latest_version.clone()),
                |r| &r.user_id,
                desc,
                (query.limit, query.offset),
            ));
        }
        let key = |r: &BridgeUserSessionsRow| match query.sort {
            "started" => Some(r.first_started_at.timestamp_micros()),
            "forwarded" => Some(r.forwarded_total),
            "tokens" => Some(r.tokens_total),
            _ => Some(r.last_heartbeat_at.timestamp_micros()),
        };
        Ok(sort_page(
            rows,
            key,
            |r| &r.user_id,
            desc,
            (query.limit, query.offset),
        ))
    }

    pub async fn list_bridge_hosts_for_users(
        &self,
        user_ids_in: &[String],
        stale_only: bool,
    ) -> Result<Vec<BridgeHostRow>, RepoError> {
        let cutoff = stale_cutoff();
        let sessions: Vec<BridgeSessionRow> = self
            .core
            .bridge_sessions
            .list(Some(&user_ids(user_ids_in)))
            .await?
            .into_iter()
            .filter(|s| !stale_only || s.last_heartbeat_at < cutoff)
            .collect();
        let mut hosts = fold_hosts(sessions, cutoff);
        hosts.sort_by(|a, b| {
            a.user_id
                .as_str()
                .cmp(b.user_id.as_str())
                .then(b.last_heartbeat_at.cmp(&a.last_heartbeat_at))
                .then_with(|| a.hostname.cmp(&b.hostname))
        });
        Ok(hosts)
    }

    // Why: the histogram counts machines, not sessions, for the same reason the
    // table does — a laptop restarted three times is one machine to upgrade. It
    // is capped because it is a shape, not an inventory: a fleet mid-rollout has
    // two or three versions that matter and a long tail nobody has touched.
    pub async fn list_version_counts(&self) -> Result<Vec<VersionCount>, RepoError> {
        let hosts = fold_hosts(self.core.bridge_sessions.list(None).await?, stale_cutoff());
        let mut counts: HashMap<String, i64> = HashMap::new();
        for host in hosts {
            *counts.entry(host.bridge_version).or_default() += 1;
        }
        let mut rows: Vec<VersionCount> = counts
            .into_iter()
            .map(|(bridge_version, devices)| VersionCount {
                bridge_version,
                devices,
            })
            .collect();
        rows.sort_by(|a, b| {
            b.devices
                .cmp(&a.devices)
                .then_with(|| b.bridge_version.cmp(&a.bridge_version))
        });
        rows.truncate(12);
        Ok(rows)
    }
}
