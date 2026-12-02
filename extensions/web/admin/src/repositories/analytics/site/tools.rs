//! Per-tool MCP execution statistics for the Tools tab.
//!
//! Core's MCP execution ledger is the measured plane: every row is one real
//! tool call with its own duration and status, so nothing here is attributed or
//! inferred. `execution_time_ms` is NULL while a call is still pending, which
//! is why the percentile ignores NULLs and the page reports how many rows had
//! no duration rather than treating them as zero.


use crate::util::time_range::TimeRange;

use systemprompt::mcp::repository::{ToolExecutionDimension, ToolExecutionFilter};

use super::SiteScope;
use crate::repositories::analytics::ALL_GROUPS;
use crate::repositories::{AnalyticsRepository, RepoError};

fn execution_filter(range: TimeRange, scope: &SiteScope) -> ToolExecutionFilter {
    ToolExecutionFilter {
        since: Some(range.from),
        until: Some(range.to),
        user_ids: scope.user_ids(),
        ..ToolExecutionFilter::default()
    }
}

#[derive(Debug, Clone)]
pub struct ToolStatsRow {
    pub server_name: String,
    pub tool_name: String,
    pub executions: i64,
    pub succeeded: i64,
    pub failed: i64,
    pub pending: i64,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub distinct_users: i64,
}

impl AnalyticsRepository {
    pub async fn list_tool_stats(
        &self,
        range: TimeRange,
        scope: &SiteScope,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<ToolStatsRow>, i64), RepoError> {
        let mut groups = self
            .core
            .tools
            .aggregate(
                &execution_filter(range, scope),
                Some(ToolExecutionDimension::Server),
                Some(ToolExecutionDimension::Tool),
                ALL_GROUPS,
            )
            .await?;
        groups.sort_by(|a, b| {
            b.executions
                .cmp(&a.executions)
                .then_with(|| a.sub_key.cmp(&b.sub_key))
        });
        let total = i64::try_from(groups.len()).unwrap_or(i64::MAX);
        Ok((
            groups
                .into_iter()
                .skip(usize::try_from(offset.max(0)).unwrap_or(usize::MAX))
                .take(usize::try_from(limit.max(0)).unwrap_or(usize::MAX))
                .map(|g| ToolStatsRow {
                    server_name: g.key,
                    tool_name: g.sub_key,
                    executions: g.executions,
                    succeeded: g.succeeded,
                    failed: g.failed,
                    pending: g.pending,
                    p50_ms: g.p50_ms,
                    p95_ms: g.p95_ms,
                    distinct_users: g.distinct_users,
                })
                .collect(),
            total,
        ))
    }

    pub async fn list_tool_servers(
        &self,
        range: TimeRange,
        scope: &SiteScope,
    ) -> Result<Vec<ToolServerRow>, RepoError> {
        let mut groups = self
            .core
            .tools
            .aggregate(
                &execution_filter(range, scope),
                Some(ToolExecutionDimension::Server),
                None,
                ALL_GROUPS,
            )
            .await?;
        groups.sort_by_key(|r| std::cmp::Reverse(r.executions));
        groups.truncate(25);
        Ok(groups
            .into_iter()
            .map(|g| ToolServerRow {
                server_name: g.key,
                executions: g.executions,
                succeeded: g.succeeded,
                tools: g.distinct_tools,
                distinct_users: g.distinct_users,
            })
            .collect())
    }
}

/// Server-level totals, so the tab can lead with which servers carry the
/// traffic before the per-tool table asks the reader to scan.
#[derive(Debug, Clone)]
pub struct ToolServerRow {
    pub server_name: String,
    pub executions: i64,
    pub succeeded: i64,
    pub tools: i64,
    pub distinct_users: i64,
}
