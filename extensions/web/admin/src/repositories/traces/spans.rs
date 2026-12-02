//! Per-session waterfall spans: core's decisions and gateway requests, and the
//! template's tool events, normalised into one shape.

use serde::Serialize;
use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
use systemprompt::governance::authz::DecisionFilter;
use systemprompt::identifiers::{AgentId, SessionId};
use systemprompt::traits::RequestStatus;

use super::{Span, SpanKind, SpanStatus};
use crate::repositories::{RepoError, TracesRepository};

const SPAN_CAP: i64 = 10_000;

#[derive(Debug, Serialize)]
struct GovernanceSpanRaw<'a> {
    policy: &'a str,
    decision: &'a str,
    tool_name: &'a str,
    agent_id: Option<&'a str>,
}

#[derive(Debug, Serialize)]
struct RequestSpanRaw<'a> {
    request_id: &'a str,
    provider: Option<&'a str>,
    model: Option<&'a str>,
    status: &'a str,
    latency_ms: Option<i32>,
}

#[derive(Debug, Serialize)]
struct EventSpanRaw<'a> {
    event_type: &'a str,
    tool_name: Option<&'a str>,
}

impl TracesRepository {
    async fn list_governance_spans(&self, session_id: &SessionId) -> Result<Vec<Span>, RepoError> {
        let in_session = AiRequestFilter {
            session_id: Some(session_id.clone()),
            ..AiRequestFilter::default()
        };
        let mut sessions = vec![session_id.clone()];
        sessions.extend(
            self.core
                .requests
                .aggregate(&in_session, Some(AiRequestDimension::Trace), None, SPAN_CAP)
                .await?
                .into_iter()
                .filter(|g| !g.key.is_empty())
                .map(|g| SessionId::new(g.key)),
        );
        let filter = DecisionFilter {
            session_ids: Some(sessions),
            ..DecisionFilter::default()
        };
        Ok(self
            .core
            .decisions
            .list(&filter, SPAN_CAP, 0)
            .await?
            .into_iter()
            .map(|d| {
                let started = d.created_at;
                let decision = d.decision.as_str();
                let status = if decision == "deny" {
                    SpanStatus::Deny
                } else {
                    SpanStatus::Ok
                };
                Span {
                    id: d.id.to_string(),
                    kind: SpanKind::Governance,
                    name: format!("{} / {}", d.policy, d.tool_name),
                    started_at: started,
                    ended_at: started,
                    duration_ms: 0,
                    status,
                    identity_label: Some(format_identity(
                        Some(d.user_id.as_str()),
                        d.agent_id.as_ref().map(AgentId::as_str),
                        d.agent_scope.as_deref(),
                    )),
                    provider: None,
                    model: None,
                    cost_microdollars: None,
                    latency_ms: None,
                    // Why: discard-ok: serialising a derived struct of plain fields cannot fail.
                    raw: serde_json::to_value(GovernanceSpanRaw {
                        policy: &d.policy,
                        decision,
                        tool_name: &d.tool_name,
                        agent_id: d.agent_id.as_ref().map(AgentId::as_str),
                    })
                    .unwrap_or_default(),
                }
            })
            .collect())
    }

    async fn list_request_spans(&self, session_id: &SessionId) -> Result<Vec<Span>, RepoError> {
        let filter = AiRequestFilter {
            session_id: Some(session_id.clone()),
            ..AiRequestFilter::default()
        };
        Ok(self
            .core
            .requests
            .list(&filter, SPAN_CAP, 0)
            .await?
            .into_iter()
            .map(|r| {
                let started = r.created_at;
                let ended = r.completed_at.unwrap_or_else(|| {
                    started
                        + chrono::Duration::milliseconds(
                            i64::from(r.latency_ms.unwrap_or(0)).max(0),
                        )
                });
                let dur = (ended - started).num_milliseconds().max(0);
                let status = match r.status {
                    RequestStatus::Completed => SpanStatus::Ok,
                    RequestStatus::Pending => SpanStatus::Pending,
                    RequestStatus::Rejected => SpanStatus::Rejected,
                    RequestStatus::Failed => SpanStatus::Error,
                };
                let name = match (r.provider.as_deref(), r.model.as_deref()) {
                    (Some(p), Some(m)) => format!("{p}/{m}"),
                    _ => "—".to_owned(),
                };
                Span {
                    id: r.id.to_string(),
                    kind: SpanKind::Model,
                    name,
                    started_at: started,
                    ended_at: ended,
                    duration_ms: dur,
                    status,
                    identity_label: Some(format_identity(Some(r.user_id.as_str()), None, None)),
                    provider: r.provider.clone(),
                    model: r.model.clone(),
                    cost_microdollars: Some(r.cost_microdollars),
                    latency_ms: r.latency_ms.map(i64::from),
                    // Why: discard-ok: serialising a derived struct of plain fields cannot fail.
                    raw: serde_json::to_value(RequestSpanRaw {
                        request_id: &r.request_id,
                        provider: r.provider.as_deref(),
                        model: r.model.as_deref(),
                        status: r.status.as_str(),
                        latency_ms: r.latency_ms,
                    })
                    .unwrap_or_default(),
                }
            })
            .collect())
    }

    async fn list_event_spans(&self, session_id: &SessionId) -> Result<Vec<Span>, RepoError> {
        let events = sqlx::query!(
            r#"SELECT
            id              AS "id!",
            event_type      AS "event_type!",
            tool_name,
            user_id         AS "user_id!",
            created_at      AS "created_at!"
        FROM plugin_usage_events
        WHERE session_id = $1
        ORDER BY created_at ASC"#,
            session_id.as_str(),
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(events
            .into_iter()
            .map(|e| {
                let started = e.created_at;
                let kind = if e.event_type.contains("Spawn") {
                    SpanKind::Spawn
                } else {
                    SpanKind::Tool
                };
                let name = e.tool_name.clone().unwrap_or_else(|| e.event_type.clone());
                let status = if e.event_type.contains("Failure") || e.event_type.contains("Error") {
                    SpanStatus::Error
                } else {
                    SpanStatus::Ok
                };
                Span {
                    id: e.id.clone(),
                    kind,
                    name,
                    started_at: started,
                    ended_at: started,
                    duration_ms: 0,
                    status,
                    identity_label: Some(format_identity(Some(e.user_id.as_str()), None, None)),
                    provider: None,
                    model: None,
                    cost_microdollars: None,
                    latency_ms: None,
                    // Why: discard-ok: serialising a derived struct of plain fields cannot fail.
                    raw: serde_json::to_value(EventSpanRaw {
                        event_type: &e.event_type,
                        tool_name: e.tool_name.as_deref(),
                    })
                    .unwrap_or_default(),
                }
            })
            .collect())
    }

    pub async fn list_trace_spans(&self, session_id: &SessionId) -> Result<Vec<Span>, RepoError> {
        let mut spans = self.list_governance_spans(session_id).await?;
        spans.extend(self.list_request_spans(session_id).await?);
        spans.extend(self.list_event_spans(session_id).await?);
        spans.sort_by_key(|s| s.started_at);
        Ok(spans)
    }
}

fn format_identity(user: Option<&str>, agent: Option<&str>, scope: Option<&str>) -> String {
    let user_part = user.unwrap_or("?");
    match (agent, scope) {
        (Some(a), Some(s)) => format!("{user_part} · {a} ({s})"),
        (Some(a), None) => format!("{user_part} · {a}"),
        _ => user_part.to_owned(),
    }
}
