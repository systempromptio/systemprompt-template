//! Records every MCP access outcome core's toolset host reports in the web
//! member's activity feed (`user_activity`, category `mcp_access`).

use std::sync::Arc;

use async_trait::async_trait;
use systemprompt::extension::mcp::{McpAccessEvent, McpAccessOutcome, McpAccessRecorder};
use systemprompt::identifiers::UserId;
use systemprompt::prelude::PgPool;
use systemprompt::users::UserRepository;
use systemprompt_web_admin::activity::{
    ActivityAction, ActivityCategory, ActivityEntity, ActivityEntityRef, NewActivity,
};
use systemprompt_web_admin::repositories::{AdminRepositories, UsersRepository};

const REJECTION_PRINCIPAL: &str = "mcp-access";

const MAX_REASON_LEN: usize = 117;

#[derive(Debug)]
pub(crate) struct ActivityRecorder {
    users: UserRepository,
    activity: UsersRepository,
}

impl ActivityRecorder {
    pub(crate) fn new(users: UserRepository, pool: &Arc<PgPool>) -> Self {
        Self {
            users,
            activity: AdminRepositories::new(pool).users,
        }
    }

    async fn rejection_principal(&self) -> Result<UserId, systemprompt::users::UserError> {
        if let Some(user) = self.users.find_first_anonymous().await? {
            return Ok(user.id);
        }
        Ok(self.users.create_anonymous(REJECTION_PRINCIPAL).await?.id)
    }

    async fn rejection(&self, server: &str, tool: &str, reason: &str) -> Option<NewActivity> {
        let principal = match self.rejection_principal().await {
            Ok(id) => id,
            Err(error) => {
                tracing::error!(%error, server, tool, "MCP access rejection not recorded: no rejection principal");
                return None;
            },
        };
        let shown = &reason[..reason.floor_char_boundary(MAX_REASON_LEN)];
        let ellipsis = if shown.len() < reason.len() {
            "..."
        } else {
            ""
        };
        Some(NewActivity {
            user_id: principal,
            category: ActivityCategory::McpAccess,
            action: ActivityAction::Rejected,
            entity: Some(ActivityEntityRef {
                kind: ActivityEntity::McpServer,
                id: None,
                name: Some(server.to_owned()),
            }),
            description: format!("Access rejected on {server}: {shown}{ellipsis}"),
            metadata: serde_json::json!({ "tool_name": tool, "server": server, "reason": reason }),
        })
    }
}

fn granted(user_id: &UserId, server: &str, tool: &str, action: ActivityAction) -> NewActivity {
    let (kind, name, description) = match action {
        ActivityAction::Used => (
            ActivityEntity::Tool,
            tool,
            format!("Executed '{tool}' on {server}"),
        ),
        _ => (
            ActivityEntity::McpServer,
            server,
            format!("Authenticated to {server} for '{tool}'"),
        ),
    };
    NewActivity {
        user_id: user_id.clone(),
        category: ActivityCategory::McpAccess,
        action,
        entity: Some(ActivityEntityRef {
            kind,
            id: None,
            name: Some(name.to_owned()),
        }),
        description,
        metadata: serde_json::json!({ "tool_name": tool, "server": server }),
    }
}

#[async_trait]
impl McpAccessRecorder for ActivityRecorder {
    async fn record(&self, event: McpAccessEvent<'_>) {
        let server = event.server.as_str();
        let activity = match (event.outcome, event.user_id) {
            (McpAccessOutcome::Rejected { reason } | McpAccessOutcome::Forbidden { reason }, _) => {
                self.rejection(server, event.tool, reason).await
            },
            (McpAccessOutcome::Used, Some(user_id)) => {
                Some(granted(user_id, server, event.tool, ActivityAction::Used))
            },
            (McpAccessOutcome::Authenticated, Some(user_id)) => Some(granted(
                user_id,
                server,
                event.tool,
                ActivityAction::Authenticated,
            )),
            (McpAccessOutcome::Subscribed, _) | (_, None) => None,
        };
        if let Some(activity) = activity {
            self.activity.record(activity).await;
        }
    }
}
