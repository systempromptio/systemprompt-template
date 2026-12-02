//! The request log, one page at a time: the filtered set from [`super::scan`],
//! sorted and paged in Rust, with per-row decision and tool-call counts read
//! from core for the page alone.

use std::cmp::Ordering;
use std::collections::HashMap;

use systemprompt::ai::repository::AiRequestRow;
use systemprompt::governance::authz::{DecisionDimension, DecisionFilter};
use systemprompt::identifiers::{AiRequestId, SessionId, UserId};

use super::{RequestFilter, RequestRow, RequestSortColumn, RequestSortSpec, SortDir};
use crate::repositories::analytics::ALL_GROUPS;
use crate::repositories::{AnalyticsRepository, RepoError};
use crate::util::time_range::TimeRange;

/// Pagination window for [`list_requests_paged`]: LIMIT/OFFSET plus the
/// closed sort spec, grouped since callers always pass all three together.
#[derive(Debug, Clone, Copy)]
pub struct RequestPage {
    pub sort: RequestSortSpec,
    pub limit: i64,
    pub offset: i64,
}

// Why: a row with no value for the sort column sorts last in either direction.
fn order(sort: RequestSortSpec, a: &AiRequestRow, b: &AiRequestRow) -> Ordering {
    let tokens = |r: &AiRequestRow| {
        Some(i64::from(r.input_tokens.unwrap_or(0)) + i64::from(r.output_tokens.unwrap_or(0)))
    };
    let (x, y) = match sort.column {
        RequestSortColumn::CreatedAt => (
            Some(a.created_at.timestamp_micros()),
            Some(b.created_at.timestamp_micros()),
        ),
        RequestSortColumn::Cost => (Some(a.cost_microdollars), Some(b.cost_microdollars)),
        RequestSortColumn::Latency => (a.latency_ms.map(i64::from), b.latency_ms.map(i64::from)),
        RequestSortColumn::Tokens => (tokens(a), tokens(b)),
    };
    match (x, y) {
        (Some(x), Some(y)) => match sort.dir {
            SortDir::Asc => x.cmp(&y),
            SortDir::Desc => y.cmp(&x),
        },
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

impl AnalyticsRepository {
    #[expect(
        clippy::too_many_lines,
        reason = "one page decorated with three per-page core reads"
    )]
    pub async fn list_requests_paged(
        &self,
        filter: &RequestFilter,
        range: TimeRange,
        page: RequestPage,
    ) -> Result<(Vec<RequestRow>, i64), RepoError> {
        let attribution = self.attributions().await?;
        let mut rows = self.matching_requests(filter, range, &attribution).await?;
        let total = i64::try_from(rows.len()).unwrap_or(i64::MAX);
        rows.sort_by(|a, b| order(page.sort, a, b));
        let rows: Vec<AiRequestRow> = rows
            .into_iter()
            .skip(usize::try_from(page.offset).unwrap_or(0))
            .take(usize::try_from(page.limit).unwrap_or(0))
            .collect();

        let ids: Vec<AiRequestId> = rows.iter().map(|r| r.id.clone()).collect();
        let tool_calls: HashMap<AiRequestId, i64> = self
            .core
            .ai_requests
            .count_children_for_requests(&ids)
            .await?
            .into_iter()
            .map(|c| (c.request_id, c.tool_calls))
            .collect();
        let sessions: Vec<SessionId> = rows.iter().filter_map(|r| r.session_id.clone()).collect();
        let decisions: HashMap<String, (i64, i64)> = if sessions.is_empty() {
            HashMap::new()
        } else {
            let in_page = DecisionFilter {
                session_ids: Some(sessions),
                ..DecisionFilter::default()
            };
            self.core
                .decisions
                .aggregate(&in_page, Some(DecisionDimension::Session), None, ALL_GROUPS)
                .await?
                .into_iter()
                .map(|g| (g.key, (g.total, g.denied)))
                .collect()
        };
        let users: Vec<UserId> = rows.iter().map(|r| r.user_id.clone()).collect();
        let labels = self.core.display_names(&users).await?;

        let out = rows
            .into_iter()
            .map(|r| {
                let (decision_count, deny_count) = r
                    .session_id
                    .as_ref()
                    .and_then(|s| decisions.get(s.as_str()).copied())
                    .unwrap_or((0, 0));
                let placed = attribution
                    .get(r.user_id.as_str())
                    .cloned()
                    .unwrap_or_default();
                RequestRow {
                    id: r.id.to_string(),
                    tool_call_count: tool_calls.get(&r.id).copied().unwrap_or(0),
                    request_id: r.id,
                    created_at: r.created_at,
                    user_label: labels.get(&r.user_id).cloned(),
                    user_id: r.user_id,
                    session_id: r.session_id,
                    trace_id: r.trace_id,
                    provider: r.provider.unwrap_or_default(),
                    model: r.model.unwrap_or_default(),
                    status: r.status.as_str().to_owned(),
                    input_tokens: r.input_tokens,
                    output_tokens: r.output_tokens,
                    cost_microdollars: r.cost_microdollars,
                    latency_ms: r.latency_ms,
                    error_message: r.error_message,
                    decision_count,
                    deny_count,
                    group_id: placed.group_id,
                    group_name: placed.group_name,
                    project_id: placed.project_id,
                    project_name: placed.project_name,
                }
            })
            .collect();
        Ok((out, total))
    }
}
