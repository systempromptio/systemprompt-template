//! The trace list and its stats: one rollup per session in the window, built
//! from core's request and decision aggregates and the template's tool events,
//! then filtered, sorted and paged in Rust.

use std::collections::HashMap;

use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
use systemprompt::governance::authz::{DecisionDimension, DecisionFilter};
use systemprompt::identifiers::{AgentId, SessionId, UserId};

use super::rollup::Rollup;
use super::{TraceFilter, TraceSort, TraceSortColumn, TraceSortDir, TraceStats, TraceSummary};
use crate::repositories::{RepoError, TracesRepository};
use crate::util::time_range::TimeRange;

const GROUP_CAP: i64 = 100_000;

#[derive(Debug, Clone, Copy)]
pub struct TracePage {
    pub sort: TraceSort,
    pub limit: i64,
    pub offset: i64,
}

impl TracesRepository {
    #[expect(
        clippy::too_many_lines,
        reason = "one fold per source: requests, decisions, tool events"
    )]
    async fn session_rollups(
        &self,
        range: TimeRange,
        subject_ids: Option<&[String]>,
    ) -> Result<HashMap<String, Rollup>, RepoError> {
        let user_ids: Option<Vec<UserId>> =
            subject_ids.map(|ids| ids.iter().map(UserId::new).collect());
        let requests = AiRequestFilter {
            since: Some(range.from),
            until: Some(range.to),
            user_ids: user_ids.clone(),
            ..AiRequestFilter::default()
        };
        let ai = &self.core.requests;
        let by_session = |then| {
            ai.aggregate(
                &requests,
                Some(AiRequestDimension::Session),
                then,
                GROUP_CAP,
            )
        };
        let (sums, users, models, providers, traces) = tokio::try_join!(
            by_session(None),
            by_session(Some(AiRequestDimension::User)),
            by_session(Some(AiRequestDimension::Model)),
            by_session(Some(AiRequestDimension::Provider)),
            by_session(Some(AiRequestDimension::Trace)),
        )?;
        let mut out: HashMap<String, Rollup> = HashMap::new();
        for g in sums.into_iter().filter(|g| !g.key.is_empty()) {
            let r = out.entry(g.key.clone()).or_default();
            r.seen(g.first_at, g.last_at);
            r.requests = Some(g);
        }
        let mut trace_session: HashMap<String, String> = HashMap::new();
        for g in &traces {
            if !g.key.is_empty() && !g.sub_key.is_empty() {
                trace_session.insert(g.sub_key.clone(), g.key.clone());
            }
        }
        for g in &users {
            if let Some(r) = out.get_mut(&g.key) {
                Rollup::max_into(&mut r.user_id, &g.sub_key, UserId::new);
            }
        }
        for g in models.iter().filter(|g| g.sub_key != "unrouted") {
            if let Some(r) = out.get_mut(&g.key) {
                Rollup::latest(&mut r.model, g.last_at, &g.sub_key);
            }
        }
        for g in providers.iter().filter(|g| g.sub_key != "unrouted") {
            if let Some(r) = out.get_mut(&g.key) {
                Rollup::latest(&mut r.provider, g.last_at, &g.sub_key);
            }
        }
        for g in &traces {
            if let Some(r) = out.get_mut(&g.key) {
                Rollup::latest(&mut r.trace, g.last_at, &g.sub_key);
            }
        }

        let decisions = DecisionFilter {
            since: Some(range.from),
            until: Some(range.to),
            user_ids,
            ..DecisionFilter::default()
        };
        let gov = &self.core.decisions;
        let by = |then| {
            gov.aggregate(
                &decisions,
                Some(DecisionDimension::Session),
                Some(then),
                GROUP_CAP,
            )
        };
        let (by_trace, users, agents, scopes, policies, verdicts) = tokio::try_join!(
            by(DecisionDimension::Trace),
            by(DecisionDimension::User),
            by(DecisionDimension::Agent),
            by(DecisionDimension::AgentScope),
            by(DecisionDimension::Policy),
            by(DecisionDimension::Decision),
        )?;
        let session_of = |session: &str, trace: &str| -> Option<String> {
            trace_session
                .get(trace)
                .cloned()
                .or_else(|| (!session.is_empty()).then(|| session.to_owned()))
                .or_else(|| (!trace.is_empty()).then(|| trace.to_owned()))
        };
        for g in &by_trace {
            let Some(key) = session_of(&g.key, &g.sub_key) else {
                continue;
            };
            let r = out.entry(key).or_default();
            r.seen(g.first_at, g.last_at);
            r.governance_count += g.total;
            r.deny_count += g.denied;
        }
        for g in &users {
            if let Some(r) = out.get_mut(&g.key) {
                Rollup::max_into(&mut r.user_id, &g.sub_key, UserId::new);
            }
        }
        for g in &agents {
            if let Some(r) = out.get_mut(&g.key) {
                Rollup::max_into(&mut r.agent_id, &g.sub_key, AgentId::new);
            }
        }
        for g in &scopes {
            if let Some(r) = out.get_mut(&g.key) {
                Rollup::max_into(&mut r.agent_scope, &g.sub_key, std::convert::identity);
            }
        }
        for g in &policies {
            if let Some(r) = out.get_mut(&g.key) {
                r.policies.insert(g.sub_key.clone());
            }
        }
        for g in &verdicts {
            if let Some(r) = out.get_mut(&g.key) {
                r.decisions.insert(g.sub_key.clone());
            }
        }

        let events = sqlx::query!(
            r#"SELECT session_id AS "session_id!", MAX(user_id) AS user_id,
                  MIN(created_at) AS first_at, MAX(created_at) AS last_at,
                  COUNT(*)::bigint AS "events!",
                  COUNT(*) FILTER (WHERE tool_name IS NOT NULL)::bigint AS "tool_calls!",
                  MODE() WITHIN GROUP (ORDER BY tool_name) AS top_tool
             FROM plugin_usage_events
            WHERE created_at >= $1 AND created_at < $2 AND session_id IS NOT NULL
              AND ($3::TEXT[] IS NULL OR user_id = ANY($3))
            GROUP BY session_id"#,
            range.from,
            range.to,
            subject_ids,
        )
        .fetch_all(&self.pool)
        .await?;
        for e in events {
            let r = out.entry(e.session_id).or_default();
            r.seen(e.first_at, e.last_at);
            if let Some(user) = e.user_id.as_deref() {
                Rollup::max_into(&mut r.user_id, user, UserId::new);
            }
            r.event_count = e.events;
            r.tool_call_count = e.tool_calls;
            r.top_tool = e.top_tool;
        }
        Ok(out)
    }

    pub async fn list_traces(
        &self,
        filter: TraceFilter<'_>,
        range: TimeRange,
        page: TracePage,
    ) -> Result<(Vec<TraceSummary>, i64), RepoError> {
        let mut rows: Vec<(String, Rollup)> = self
            .session_rollups(range, filter.subject_ids)
            .await?
            .into_iter()
            .filter(|(_, r)| {
                filter
                    .user_id
                    .is_none_or(|u| r.user_id.as_ref().map(UserId::as_str) == Some(u))
                    && filter
                        .agent_id
                        .is_none_or(|a| r.agent_id.as_ref().map(AgentId::as_str) == Some(a))
                    && filter
                        .agent_scope
                        .is_none_or(|s| r.agent_scope.as_deref() == Some(s))
                    && filter.policy.is_none_or(|p| r.policies.contains(p))
                    && filter.decision.is_none_or(|d| r.decisions.contains(d))
                    && (!filter.error_only || r.errors() > 0)
                    && (!filter.deny_only || r.deny_count > 0)
            })
            .collect();
        let total = i64::try_from(rows.len()).unwrap_or(i64::MAX);
        let key = |r: &Rollup| -> i64 {
            match page.sort.column {
                TraceSortColumn::StartedAt => r.started_at.map_or(0, |t| t.timestamp_millis()),
                TraceSortColumn::Duration => r.active_ms(),
                TraceSortColumn::SpanCount => {
                    r.requests.as_ref().map_or(0, |a| a.requests)
                        + r.governance_count
                        + r.event_count
                },
                TraceSortColumn::Cost => r.requests.as_ref().map_or(0, |a| a.cost_microdollars),
                TraceSortColumn::Tokens => r.requests.as_ref().map_or(0, |a| a.total_tokens),
            }
        };
        rows.sort_by(|(a_id, a), (b_id, b)| {
            let order = key(a).cmp(&key(b));
            match page.sort.dir {
                TraceSortDir::Asc => order,
                TraceSortDir::Desc => order.reverse(),
            }
            .then_with(|| a_id.cmp(b_id))
        });
        let offset = usize::try_from(page.offset).unwrap_or(0);
        let limit = usize::try_from(page.limit).unwrap_or(0);
        let rows: Vec<(String, Rollup)> = rows.into_iter().skip(offset).take(limit).collect();
        let ids: Vec<UserId> = rows.iter().filter_map(|(_, r)| r.user_id.clone()).collect();
        let labels = self.core.display_names(&ids).await?;
        Ok((
            rows.into_iter()
                .map(|(id, r)| {
                    let label = r.user_id.as_ref().and_then(|u| labels.get(u).cloned());
                    r.summary(SessionId::new(id), label)
                })
                .collect(),
            total,
        ))
    }

    // Why: percentiles are over the active time of the traces that issued at
    // least one request; a governance-only trace has no latency and would drag
    // every percentile to zero.
    pub async fn get_trace_stats(
        &self,
        range: TimeRange,
        subject_ids: Option<&[String]>,
    ) -> Result<TraceStats, RepoError> {
        let rollups = self.session_rollups(range, subject_ids).await?;
        let mut active: Vec<i64> = Vec::new();
        let mut stats = TraceStats {
            total_traces: i64::try_from(rollups.len()).unwrap_or(i64::MAX),
            ..TraceStats::default()
        };
        for r in rollups.values() {
            stats.error_count += i64::from(r.errors() > 0);
            stats.deny_count += i64::from(r.deny_count > 0);
            if let Some(a) = &r.requests {
                active.push(a.total_latency_ms);
                stats.total_cost_microdollars += a.cost_microdollars;
                stats.total_tokens += a.total_tokens;
            }
        }
        active.sort_unstable();
        let pick = |percent: usize| -> i64 {
            let rank = (percent * active.len()).div_ceil(100).max(1);
            active.get(rank - 1).copied().unwrap_or(0)
        };
        stats.p50_active_ms = pick(50);
        stats.p95_active_ms = pick(95);
        stats.p99_active_ms = pick(99);
        Ok(stats)
    }
}
