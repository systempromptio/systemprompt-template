//! The user index listing and its filter options.

use std::collections::HashMap;

use systemprompt::identifiers::Email;
use systemprompt::users::UserStatus;

use crate::repositories::scope::SubjectScope;
use crate::repositories::{RepoError, UsersRepository, display_name};
use crate::types::UserSummary;

impl UsersRepository {
    // Why: The scope is a parameter rather than a filter the caller applies
    // afterwards, so a non-console caller can never be handed the every-user
    // listing. The gateway and MCP members' activity is merged in by
    // `member_activity` in the builds that link them.
    pub async fn list_users(&self, scope: &SubjectScope) -> Result<Vec<UserSummary>, RepoError> {
        let users = self.list_scoped_people(scope).await?;
        let ids: Vec<String> = users.iter().map(|u| u.id.to_string()).collect();
        let mut activity: HashMap<String, _> = sqlx::query!(
            r#"SELECT u.id AS "user_id!",
                  pe.last_pe, COALESCE(pe.total, 0)::BIGINT AS "total!",
                  COALESCE(pe.prompts, 0)::BIGINT AS "prompts!",
                  COALESCE(pe.sessions, 0)::BIGINT AS "sessions!",
                  lt.tool_name AS last_tool,
                  COALESCE(b.total_bytes, 0)::BIGINT AS "bytes!",
                  COALESCE(ua.logins, 0)::BIGINT AS "logins!", ua.last_ua
             FROM UNNEST($1::TEXT[]) AS u(id)
             LEFT JOIN (SELECT user_id, MAX(created_at) AS last_pe, COUNT(*) AS total,
                               COUNT(*) FILTER (WHERE event_type LIKE '%UserPromptSubmit%') AS prompts,
                               COUNT(DISTINCT session_id) AS sessions
                          FROM plugin_usage_events WHERE user_id = ANY($1) GROUP BY user_id) pe
                    ON pe.user_id = u.id
             LEFT JOIN LATERAL (SELECT p2.tool_name FROM plugin_usage_events p2
                                 WHERE p2.user_id = u.id ORDER BY p2.created_at DESC LIMIT 1) lt
                    ON TRUE
             LEFT JOIN (SELECT user_id, COALESCE(SUM(content_input_bytes), 0)
                                        + COALESCE(SUM(content_output_bytes), 0) AS total_bytes
                          FROM plugin_usage_daily WHERE user_id = ANY($1) GROUP BY user_id) b
                    ON b.user_id = u.id
             LEFT JOIN (SELECT user_id, COUNT(*) FILTER (WHERE category = 'login') AS logins,
                               MAX(created_at) AS last_ua
                          FROM user_activity WHERE user_id = ANY($1) GROUP BY user_id) ua
                    ON ua.user_id = u.id"#,
            &ids,
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.user_id.clone(), r))
        .collect();
        let mut rows: Vec<UserSummary> = users
            .into_iter()
            .map(|u| {
                let a = activity.remove(u.id.as_str());
                UserSummary {
                    display_name: Some(display_name(&u)),
                    email: Email::try_new(u.email.clone()).ok(),
                    is_active: u.status == UserStatus::Active,
                    last_active: a.as_ref().and_then(|a| a.last_pe.max(a.last_ua)),
                    total_events: a.as_ref().map_or(0, |a| a.total),
                    last_tool: a.as_ref().and_then(|a| a.last_tool.clone()),
                    custom_skills_count: 0,
                    preferred_client: None,
                    prompts: a.as_ref().map_or(0, |a| a.prompts),
                    sessions: a.as_ref().map_or(0, |a| a.sessions),
                    bytes: a.as_ref().map_or(0, |a| a.bytes),
                    logins: a.as_ref().map_or(0, |a| a.logins),
                    user_id: u.id,
                    roles: u.roles,
                }
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.is_active));
        #[cfg(any(feature = "gateway", feature = "mcp"))]
        let rows = {
            let mut rows = rows;
            self.merge_member_activity(&mut rows).await?;
            rows
        };
        Ok(rows)
    }

    pub async fn list_distinct_roles(&self) -> Result<Vec<String>, RepoError> {
        let mut roles: Vec<String> = self
            .core
            .users
            .list_all()
            .await?
            .into_iter()
            .flat_map(|u| u.roles)
            .filter(|r| !["anonymous", "a2a", "mcp", "service"].contains(&r.as_str()))
            .collect();
        roles.sort();
        roles.dedup();
        // Why: the user-detail role picker is built from this list, so a role
        // nobody holds yet would be unassignable — which is exactly the state a
        // fresh instance is in for `project_manager`. The three roles this
        // installation defines are always offered.
        for known in [
            crate::types::ROLE_ADMIN,
            crate::types::ROLE_USER,
            crate::types::ROLE_PROJECT_MANAGER,
        ] {
            if !roles.iter().any(|r| r == known) {
                roles.push(known.to_owned());
            }
        }
        roles.sort();
        Ok(roles)
    }
}
