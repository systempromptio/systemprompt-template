//! Tool-call traffic per MCP server: the rollup, the per-tool split, and the
//! raw call log.
//!
//! Core's MCP execution ledger is the only record of what a server actually
//! did, so every figure the MCP pages show about behaviour comes from here.
//! Failures are counted separately from timeouts because they are different
//! operator problems: a failing tool is a bug, a timing-out one is capacity.

use std::collections::HashMap;

use chrono::{Duration, Utc};
use systemprompt::identifiers::{McpExecutionId, SessionId, UserId};
use systemprompt::mcp::repository::{ToolExecutionDimension, ToolExecutionFilter};

use crate::repositories::{McpRepository, RepoError};

const ALL_GROUPS: i64 = 100_000;

fn hours_ago(hours: i64) -> chrono::DateTime<Utc> {
    Utc::now() - Duration::hours(hours)
}

#[derive(Debug, Clone)]
pub struct McpServerActivity {
    pub server_name: String,
    pub calls: i64,
    pub failures: i64,
    pub timeouts: i64,
    pub distinct_users: i64,
    pub distinct_tools: i64,
    pub avg_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub last_call_at: Option<chrono::DateTime<Utc>>,
    pub prior_calls: i64,
}

impl McpRepository {
    // Why: Per-server call volume over a window, with the preceding window of equal
    // length beside it so every headline number can carry a delta.
    pub async fn list_mcp_server_activity(
        &self,
        window_hours: i64,
    ) -> Result<Vec<McpServerActivity>, RepoError> {
        let tools = &self.core.tools;
        let window = ToolExecutionFilter {
            since: Some(hours_ago(window_hours)),
            ..ToolExecutionFilter::default()
        };
        let prior_filter = ToolExecutionFilter {
            since: Some(hours_ago(window_hours * 2)),
            until: window.since,
            ..ToolExecutionFilter::default()
        };
        let prior: HashMap<String, i64> = tools
            .aggregate(
                &prior_filter,
                Some(ToolExecutionDimension::Server),
                None,
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .map(|g| (g.key, g.executions))
            .collect();
        let mut by_status: HashMap<(String, String), i64> = HashMap::new();
        for g in tools
            .aggregate(
                &window,
                Some(ToolExecutionDimension::Server),
                Some(ToolExecutionDimension::Status),
                ALL_GROUPS,
            )
            .await?
        {
            by_status.insert((g.key, g.sub_key), g.executions);
        }
        let status = |server: &str, s: &str| {
            by_status
                .get(&(server.to_owned(), s.to_owned()))
                .copied()
                .unwrap_or(0)
        };
        let mut rows: Vec<McpServerActivity> = tools
            .aggregate(
                &window,
                Some(ToolExecutionDimension::Server),
                None,
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .map(|g| McpServerActivity {
                failures: status(&g.key, "failed"),
                timeouts: status(&g.key, "timeout"),
                prior_calls: prior.get(&g.key).copied().unwrap_or(0),
                server_name: g.key,
                calls: g.executions,
                distinct_users: g.distinct_users,
                distinct_tools: g.distinct_tools,
                avg_ms: g.avg_ms,
                p95_ms: g.p95_ms,
                last_call_at: g.last_at,
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.calls));
        Ok(rows)
    }

    // Why: The tools one server has actually served, busiest first.
    pub async fn list_mcp_tool_stats(
        &self,
        server_name: &str,
        window_hours: i64,
        limit: i64,
    ) -> Result<Vec<McpToolStat>, RepoError> {
        let filter = ToolExecutionFilter {
            since: Some(hours_ago(window_hours)),
            server_name: Some(systemprompt::identifiers::McpServerId::new(server_name)),
            ..ToolExecutionFilter::default()
        };
        let mut rows: Vec<McpToolStat> = self
            .core
            .tools
            .aggregate(
                &filter,
                Some(ToolExecutionDimension::Tool),
                None,
                ALL_GROUPS,
            )
            .await?
            .into_iter()
            .map(|g| McpToolStat {
                tool_name: g.key,
                calls: g.executions,
                failures: g.failed,
                distinct_users: g.distinct_users,
                avg_ms: g.avg_ms,
                max_ms: g.max_ms,
                last_call_at: g.last_at,
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.calls));
        rows.truncate(usize::try_from(limit).unwrap_or(0));
        Ok(rows)
    }

    // Why: One page of a server's call log, newest first, with the unpaged total.
    pub async fn list_mcp_executions_paged(
        &self,
        server_name: &str,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<McpExecutionRow>, i64), RepoError> {
        let filter = ToolExecutionFilter {
            server_name: Some(systemprompt::identifiers::McpServerId::new(server_name)),
            ..ToolExecutionFilter::default()
        };
        let total = self.core.tools.totals(&filter).await?.executions;
        let rows = self.core.tools.list(&filter, limit, offset).await?;
        Ok((
            rows.into_iter()
                .map(|r| McpExecutionRow {
                    execution_id: r.execution_id,
                    tool_name: r.tool_name.as_str().to_owned(),
                    status: r.status.as_str().to_owned(),
                    started_at: r.started_at,
                    execution_time_ms: r.execution_time_ms,
                    user_id: r.user_id,
                    session_id: r.session_id,
                    trace_id: r.trace_id.map(|t| t.to_string()),
                    error_message: r.error_message,
                })
                .collect(),
            total,
        ))
    }
}

#[derive(Debug, Clone)]
pub struct McpToolStat {
    pub tool_name: String,
    pub calls: i64,
    pub failures: i64,
    pub distinct_users: i64,
    pub avg_ms: Option<f64>,
    pub max_ms: Option<i32>,
    pub last_call_at: Option<chrono::DateTime<Utc>>,
}


#[derive(Debug, Clone)]
pub struct McpExecutionRow {
    pub execution_id: McpExecutionId,
    pub tool_name: String,
    pub status: String,
    pub started_at: chrono::DateTime<Utc>,
    pub execution_time_ms: Option<i32>,
    pub user_id: UserId,
    pub session_id: Option<SessionId>,
    pub trace_id: Option<String>,
    pub error_message: Option<String>,
}
