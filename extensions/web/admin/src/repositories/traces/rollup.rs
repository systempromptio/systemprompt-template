//! One session's figures, folded from its requests, decisions and tool events.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use systemprompt::ai::repository::AiRequestAggregate;
use systemprompt::identifiers::{AgentId, SessionId, TraceId, UserId};

use super::TraceSummary;

pub(super) type Stamped = Option<(DateTime<Utc>, String)>;

#[derive(Debug, Default)]
pub(super) struct Rollup {
    pub(super) started_at: Option<DateTime<Utc>>,
    pub(super) ended_at: Option<DateTime<Utc>>,
    pub(super) user_id: Option<UserId>,
    pub(super) agent_id: Option<AgentId>,
    pub(super) agent_scope: Option<String>,
    pub(super) trace: Stamped,
    pub(super) model: Stamped,
    pub(super) provider: Stamped,
    pub(super) requests: Option<AiRequestAggregate>,
    pub(super) governance_count: i64,
    pub(super) deny_count: i64,
    pub(super) event_count: i64,
    pub(super) tool_call_count: i64,
    pub(super) top_tool: Option<String>,
    pub(super) policies: HashSet<String>,
    pub(super) decisions: HashSet<String>,
}

impl Rollup {
    pub(super) fn seen(&mut self, first: Option<DateTime<Utc>>, last: Option<DateTime<Utc>>) {
        self.started_at = match (self.started_at, first) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        self.ended_at = match (self.ended_at, last) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
    }

    pub(super) fn max_into<T: ToString>(
        slot: &mut Option<T>,
        value: &str,
        make: impl FnOnce(String) -> T,
    ) {
        if !value.is_empty() && slot.as_ref().is_none_or(|s| s.to_string().as_str() < value) {
            *slot = Some(make(value.to_owned()));
        }
    }

    pub(super) fn latest(
        slot: &mut Stamped,
        at: Option<DateTime<Utc>>,
        value: &str,
    ) {
        let (Some(at), false) = (at, value.is_empty()) else {
            return;
        };
        if slot.as_ref().is_none_or(|(t, _)| *t < at) {
            *slot = Some((at, value.to_owned()));
        }
    }

    pub(super) fn active_ms(&self) -> i64 {
        self.requests.as_ref().map_or(0, |r| r.total_latency_ms)
    }

    pub(super) fn errors(&self) -> i64 {
        self.requests.as_ref().map_or(0, |r| r.errors)
    }

    pub(super) fn summary(self, session_id: SessionId, user_label: Option<String>) -> TraceSummary {
        let started_at = self.started_at.unwrap_or_default();
        let ended_at = self.ended_at.unwrap_or(started_at);
        let active_ms = self.active_ms();
        let error_count = self.errors();
        let r = self.requests.unwrap_or_default();
        TraceSummary {
            session_id,
            trace_id: self.trace.map(|(_, t)| TraceId::new(t)),
            started_at,
            ended_at,
            active_ms,
            window_ms: (ended_at - started_at).num_milliseconds(),
            user_id: self.user_id,
            user_label,
            agent_id: self.agent_id,
            agent_scope: self.agent_scope,
            model: self.model.map(|(_, m)| m),
            provider: self.provider.map(|(_, p)| p),
            span_count: r.requests + self.governance_count + self.event_count,
            request_count: r.requests,
            tool_call_count: self.tool_call_count,
            governance_count: self.governance_count,
            deny_count: self.deny_count,
            total_tokens: r.total_tokens,
            input_tokens: r.input_tokens,
            output_tokens: r.output_tokens,
            total_cost_microdollars: r.cost_microdollars,
            total_latency_ms: r.total_latency_ms,
            cache_hit_any: r.cache_read_tokens > 0,
            top_tool: self.top_tool,
            has_error: error_count > 0,
            error_count,
            has_deny: self.deny_count > 0,
        }
    }
}
