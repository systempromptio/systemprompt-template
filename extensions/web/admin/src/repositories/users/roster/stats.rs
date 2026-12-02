//! The roster's headline numbers — the KPI row, and every filter chip's count.
//!
//! Computed over the same member rows the roster table filters, so the tiles
//! and the table can never disagree about how many people there are.

use serde::Serialize;

use super::members::{inactive_30d, no_role};
use crate::repositories::scope::SubjectScope;
use crate::repositories::{RepoError, UsersRepository};

/// The five numbers the KPI row states, each one also a filter chip's count.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct RosterStats {
    pub total: i64,
    pub active: i64,
    pub unassigned: i64,
    pub no_role: i64,
    pub inactive_30d: i64,
    #[cfg(feature = "gateway")]
    pub spend: RosterSpend,
}

/// The gateway spend the roster's two money KPIs state.
#[cfg(feature = "gateway")]
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct RosterSpend {
    pub requests: i64,
    pub cost_microdollars: i64,
    // Why: the previous window, so the two spend KPIs can carry a delta rather
    // than a bare number the reader has nothing to compare against.
    pub prior_cost_microdollars: i64,
    pub prior_requests: i64,
}

fn count(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

impl UsersRepository {
    pub async fn get_roster_stats(&self, scope: &SubjectScope) -> Result<RosterStats, RepoError> {
        let members = self.list_members(scope).await?;
        #[cfg(feature = "gateway")]
        let spend = {
            use chrono::{Duration, Utc};
            use systemprompt::ai::repository::AiRequestFilter;
            let window = Duration::days(i64::from(super::WINDOW_DAYS));
            let now = Utc::now();
            let ids = members.iter().map(|m| m.row.user_id.clone()).collect();
            let current = AiRequestFilter {
                user_ids: Some(ids),
                since: Some(now - window),
                ..AiRequestFilter::default()
            };
            let prior = AiRequestFilter {
                since: Some(now - window - window),
                until: Some(now - window),
                ..current.clone()
            };
            let current = self.core.requests.totals(&current).await?;
            let prior = self.core.requests.totals(&prior).await?;
            RosterSpend {
                requests: current.requests,
                cost_microdollars: current.cost_microdollars,
                prior_cost_microdollars: prior.cost_microdollars,
                prior_requests: prior.requests,
            }
        };
        Ok(RosterStats {
            total: count(members.len()),
            active: count(members.iter().filter(|m| m.row.is_active).count()),
            unassigned: count(members.iter().filter(|m| !m.grouped).count()),
            no_role: count(members.iter().filter(|m| no_role(&m.row.roles)).count()),
            inactive_30d: count(
                members
                    .iter()
                    .filter(|m| {
                        inactive_30d(m.last_request.max(m.last_session).max(m.last_console))
                    })
                    .count(),
            ),
            #[cfg(feature = "gateway")]
            spend,
        })
    }
}
