//! Session-detail repository — drives `/admin/sessions/{id}`.
//!
//! A session groups every AI request, context, and trace produced by a single
//! interactive run. This module assembles the header row from
//! `plugin_session_summaries` (when present) plus core's request rollup, and
//! returns the contexts/traces/requests that belong to the session.
//!
//! Three id shapes reach `/admin/sessions/{id}` and all resolve here: the
//! gateway's own `sess_…` id (`ai_requests.session_id`), the Claude Code
//! session uuid (`ai_requests.client_session_id`, which is also
//! `plugin_session_summaries.session_id`), and a hook-only session that never
//! produced gateway traffic. Core's request filter matches `session_id OR
//! client_session_id`, so one page answers whichever id the link carried.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
use systemprompt::identifiers::{AiRequestId, ContextId, PluginId, SessionId, TraceId, UserId};

use super::ALL_GROUPS;
use crate::repositories::{AnalyticsRepository, RepoError};

#[derive(Debug, Clone)]
pub struct SessionHeader {
    pub session_id: SessionId,
    pub user_id: Option<UserId>,
    pub display_name: Option<String>,
    pub groups: Vec<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub last_activity_at: Option<DateTime<Utc>>,
    pub status: Option<String>,
    pub model: Option<String>,
    pub plugin_id: Option<PluginId>,
    pub ai_title: Option<String>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SessionKpis {
    pub request_count: i64,
    pub context_count: i64,
    pub trace_count: i64,
    pub error_count: i64,
    pub total_input_tokens: i64,
    pub total_output_tokens: i64,
    pub total_cost_microdollars: i64,
}

#[derive(Debug, Clone)]
pub struct SessionContextRow {
    pub context_id: ContextId,
    pub name: Option<String>,
    // Why: the resolved conversation title from `conversation_rollups`, so the
    // row never has to show a bare id.
    pub title: String,
    pub turn_count: i64,
    pub request_count: i64,
    pub last_request_at: Option<DateTime<Utc>>,
    pub model: Option<String>,
    pub total_input_tokens: i64,
    pub total_output_tokens: i64,
    pub cost_microdollars: i64,
    pub error_count: i64,
}

#[derive(Debug, Clone)]
pub struct SessionTraceRow {
    pub trace_id: TraceId,
    pub request_count: i64,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub error_count: i64,
}

#[derive(Debug, Clone)]
pub struct SessionRequestRow {
    pub id: AiRequestId,
    pub context_id: Option<ContextId>,
    pub trace_id: Option<TraceId>,
    // Why: NULL for a gateway-rejected request, which never reached a provider.
    pub model: Option<String>,
    pub status: String,
    pub latency_ms: Option<i32>,
    pub cost_microdollars: i64,
    pub created_at: DateTime<Utc>,
}

const SESSION_ROWS: i64 = 200;

fn in_session(session_id: &SessionId) -> AiRequestFilter {
    AiRequestFilter {
        session_id: Some(session_id.clone()),
        ..AiRequestFilter::default()
    }
}

impl AnalyticsRepository {
    pub async fn find_session_header(
        &self,
        session_id: &SessionId,
    ) -> Result<Option<SessionHeader>, RepoError> {
        let filter = in_session(session_id);
        let requests = &self.core.requests;
        let totals = requests.totals(&filter).await?;
        let latest = requests.list(&filter, 1, 0).await?.pop();
        let model = requests
            .aggregate(&filter, Some(AiRequestDimension::Model), None, ALL_GROUPS)
            .await?
            .into_iter()
            .filter(|g| g.key != "unrouted")
            .max_by_key(|g| g.last_at)
            .map(|g| g.key);
        let summary = sqlx::query!(
            r#"SELECT user_id, started_at, ended_at, status, model, plugin_id AS "plugin_id: PluginId", ai_title
             FROM plugin_session_summaries WHERE session_id = $1 LIMIT 1"#,
            session_id.as_str()
        )
        .fetch_optional(&self.pool)
        .await?;
        if totals.requests == 0 && summary.is_none() {
            return Ok(None);
        }
        let user_id = summary
            .as_ref()
            .map(|s| UserId::new(&s.user_id))
            .or_else(|| latest.map(|r| r.user_id));
        let (display_name, groups) = match &user_id {
            Some(id) => (
                self.core
                    .users_by_id(std::slice::from_ref(id))
                    .await?
                    .remove(id)
                    .and_then(|u| u.display_name),
                sqlx::query_scalar!(
                    r#"SELECT group_id AS "group_id!" FROM user_groups_of($2) WHERE user_id = $1"#,
                    id.as_str(),
                    &self.core.person_ids(Some(std::slice::from_ref(id))).await?
                )
                .fetch_all(&self.pool)
                .await?,
            ),
            None => (None, Vec::new()),
        };
        let hook_last = summary.as_ref().and_then(|s| s.ended_at.or(s.started_at));
        Ok(Some(SessionHeader {
            session_id: session_id.clone(),
            user_id,
            display_name,
            groups,
            started_at: summary
                .as_ref()
                .and_then(|s| s.started_at)
                .or(totals.first_at),
            last_activity_at: totals.last_at.max(hook_last),
            status: summary.as_ref().and_then(|s| s.status.clone()),
            model: summary.as_ref().and_then(|s| s.model.clone()).or(model),
            plugin_id: summary.as_ref().and_then(|s| s.plugin_id.clone()),
            ai_title: summary.and_then(|s| s.ai_title),
        }))
    }

    pub async fn get_session_kpis(&self, session_id: &SessionId) -> Result<SessionKpis, RepoError> {
        let totals = self.core.requests.totals(&in_session(session_id)).await?;
        Ok(SessionKpis {
            request_count: totals.requests,
            context_count: totals.distinct_contexts,
            trace_count: totals.distinct_traces,
            error_count: totals.errors,
            total_input_tokens: totals.input_tokens,
            total_output_tokens: totals.output_tokens,
            total_cost_microdollars: totals.cost_microdollars,
        })
    }

    pub async fn list_session_contexts(
        &self,
        session_id: &SessionId,
    ) -> Result<Vec<SessionContextRow>, RepoError> {
        let legacy = ContextId::legacy_context_row();
        let filter = in_session(session_id);
        let requests = &self.core.requests;
        let groups: Vec<_> = requests
            .aggregate(&filter, Some(AiRequestDimension::Context), None, ALL_GROUPS)
            .await?
            .into_iter()
            .filter(|g| g.key != legacy.as_str())
            .collect();
        let mut models: HashMap<String, String> = HashMap::new();
        for g in requests
            .aggregate(
                &filter,
                Some(AiRequestDimension::Context),
                Some(AiRequestDimension::Model),
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .filter(|g| g.sub_key != "unrouted")
        {
            let slot = models.entry(g.key).or_default();
            if *slot < g.sub_key {
                *slot = g.sub_key;
            }
        }
        let ids: Vec<String> = groups.iter().map(|g| g.key.clone()).collect();
        let titles: HashMap<String, (String, i64)> = sqlx::query!(
            r#"SELECT c AS "context_id!",
                  conversation_title(c, m.client_session_id) AS "title!",
                  COALESCE(m.turn_count, 0)::bigint AS "turn_count!"
             FROM UNNEST($1::text[]) AS c
             LEFT JOIN conversation_metrics_for($1::text[]) m ON m.context_id = c"#,
            &ids
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.context_id, (r.title, r.turn_count)))
        .collect();
        let names = self.context_names(&ids).await?;
        let mut rows: Vec<SessionContextRow> = groups
            .into_iter()
            .filter_map(|g| {
                let (title, turn_count) = titles.get(&g.key).cloned().unwrap_or_default();
                Some(SessionContextRow {
                    name: names.get(&g.key).cloned(),
                    model: models.get(&g.key).cloned(),
                    context_id: ContextId::try_new(g.key).ok()?,
                    title,
                    turn_count,
                    request_count: g.requests,
                    last_request_at: g.last_at,
                    total_input_tokens: g.input_tokens,
                    total_output_tokens: g.output_tokens,
                    cost_microdollars: g.cost_microdollars,
                    error_count: g.errors,
                })
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.last_request_at));
        rows.truncate(usize::try_from(SESSION_ROWS).unwrap_or(0));
        Ok(rows)
    }

    async fn context_names(&self, ids: &[String]) -> Result<HashMap<String, String>, RepoError> {
        let ids: Vec<ContextId> = ids
            .iter()
            .filter_map(|id| ContextId::try_new(id).ok())
            .collect();
        Ok(self
            .core
            .contexts
            .list_records(&ids)
            .await?
            .into_iter()
            .map(|c| (c.context_id.to_string(), c.name))
            .collect())
    }

    pub async fn list_session_traces(
        &self,
        session_id: &SessionId,
    ) -> Result<Vec<SessionTraceRow>, RepoError> {
        let mut rows: Vec<SessionTraceRow> = self
            .core
            .requests
            .aggregate(
                &in_session(session_id),
                Some(AiRequestDimension::Trace),
                None,
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .filter(|g| !g.key.is_empty())
            .map(|g| SessionTraceRow {
                trace_id: TraceId::new(g.key),
                request_count: g.requests,
                started_at: g.first_at,
                ended_at: g.last_at,
                error_count: g.errors,
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.started_at));
        rows.truncate(usize::try_from(SESSION_ROWS).unwrap_or(0));
        Ok(rows)
    }

    pub async fn list_session_requests(
        &self,
        session_id: &SessionId,
    ) -> Result<Vec<SessionRequestRow>, RepoError> {
        let legacy = ContextId::legacy_context_row();
        Ok(self
            .core
            .requests
            .list(&in_session(session_id), SESSION_ROWS, 0)
            .await?
            .into_iter()
            .map(|r| SessionRequestRow {
                id: r.id,
                context_id: (r.context_id != legacy).then_some(r.context_id),
                trace_id: r.trace_id,
                model: r.model,
                status: r.status.as_str().to_owned(),
                latency_ms: r.latency_ms,
                cost_microdollars: r.cost_microdollars,
                created_at: r.created_at,
            })
            .collect())
    }
}
