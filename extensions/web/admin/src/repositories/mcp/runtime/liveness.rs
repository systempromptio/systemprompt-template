//! Who is attached to an MCP server, and under what identity.
//!
//! The heartbeat half of liveness lives in `repositories::overview::liveness`,
//! which the dashboard also reads — one query answers "when did this server
//! last speak" for both surfaces. What this module adds is the part only the
//! MCP pages need: the live sessions bound to a principal, and the
//! per-session detail behind the count.
//!
//! Whether a server is alive is not decided here either: that rule is
//! `repositories::overview::liveness::liveness_state`, and the MCP pages call
//! it with the heartbeat that module reads. One rule, one interval, two pages.

use crate::repositories::{McpRepository, RepoError};
use systemprompt::identifiers::{McpServerId, SessionId, UserId};
use systemprompt::mcp::repository::McpSessionStatus;

#[derive(Debug, Clone)]
pub struct McpSessionPrincipalCount {
    pub server_id: McpServerId,
    pub bound_sessions: i64,
    pub distinct_users: i64,
}

impl McpRepository {
    // Why: The proxy binds each session to its server and principal at the edge
    // (core mcp migration 021), so a server with open sessions and none bound is a
    // server nothing has authenticated through.
    pub async fn list_mcp_session_principal_counts(
        &self,
    ) -> Result<Vec<McpSessionPrincipalCount>, RepoError> {
        Ok(self
            .core
            .mcp_sessions
            .list_server_session_counts()
            .await?
            .into_iter()
            .map(|r| McpSessionPrincipalCount {
                server_id: r.server_id,
                bound_sessions: r.bound_sessions,
                distinct_users: r.distinct_users,
            })
            .collect())
    }

    pub async fn list_mcp_sessions_for_server(
        &self,
        server_id: &McpServerId,
        limit: i64,
    ) -> Result<Vec<McpSessionRow>, RepoError> {
        Ok(self
            .core
            .mcp_sessions
            .list_for_server(server_id, limit)
            .await?
            .into_iter()
            .map(|s| McpSessionRow {
                session_id: s.session_id,
                user_id: s.user_id,
                status: match s.status {
                    McpSessionStatus::Active => "active",
                    McpSessionStatus::Closed => "closed",
                    McpSessionStatus::Expired => "expired",
                }
                .to_owned(),
                created_at: s.created_at,
                last_activity_at: s.last_activity_at,
                expires_at: s.expires_at,
            })
            .collect())
    }
}

#[derive(Debug, Clone)]
pub struct McpSessionRow {
    pub session_id: SessionId,
    pub user_id: Option<UserId>,
    pub status: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_activity_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}
