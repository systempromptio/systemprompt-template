//! The optional members' share of a user's activity on the user pages.
//!
//! The base listing and detail reads cover what every build installs: plugin
//! events, console activity and the bytes rollup. The gateway member's
//! requests and the MCP member's tool executions are read from core, keyed by
//! the user ids the base read returned, and folded into the same rows.

use systemprompt::identifiers::UserId;

use crate::repositories::{RepoError, UsersRepository};
use crate::types::UserSummary;

impl UsersRepository {
    pub(super) async fn merge_member_activity(
        &self,
        rows: &mut [UserSummary],
    ) -> Result<(), RepoError> {
        let ids: Vec<UserId> = rows.iter().map(|r| r.user_id.clone()).collect();
        let limit = i64::try_from(ids.len()).unwrap_or(i64::MAX);
        #[cfg(feature = "gateway")]
        {
            use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
            let filter = AiRequestFilter {
                user_ids: Some(ids.clone()),
                ..AiRequestFilter::default()
            };
            let requests = self
                .core
                .requests
                .aggregate(&filter, Some(AiRequestDimension::User), None, limit)
                .await?;
            for row in rows.iter_mut() {
                if let Some(agg) = requests.iter().find(|a| a.key == row.user_id.as_str()) {
                    row.last_active = row.last_active.max(agg.last_at);
                    row.total_events += agg.requests;
                }
            }
        }
        #[cfg(feature = "mcp")]
        {
            use systemprompt::mcp::repository::{ToolExecutionDimension, ToolExecutionFilter};
            let filter = ToolExecutionFilter {
                user_ids: Some(ids),
                ..ToolExecutionFilter::default()
            };
            let executions = self
                .core
                .tools
                .aggregate(&filter, Some(ToolExecutionDimension::User), None, limit)
                .await?;
            for row in rows.iter_mut() {
                if let Some(agg) = executions.iter().find(|a| a.key == row.user_id.as_str()) {
                    row.last_active = row.last_active.max(agg.last_at);
                }
            }
        }
        Ok(())
    }
}
