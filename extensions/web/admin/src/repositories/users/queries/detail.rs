//! Everything the single-user detail page renders.

use sqlx::PgPool;
use systemprompt::identifiers::{Email, SessionId, UserId};

use crate::activity;
use crate::types::{EventTypeCount, ToolUsageCount, UserSession, UserSummary};

pub async fn find_user_detail(
    pool: &PgPool,
    user_id: &UserId,
) -> Result<Option<crate::types::UserDetail>, sqlx::Error> {
    let row = sqlx::query_as!(
        UserSummary,
        r#"SELECT
            u.id AS "user_id!: UserId",
            COALESCE(u.display_name, u.full_name, u.name) AS display_name,
            u.email as "email?: Email",
            u.roles as "roles!: Vec<String>",
            (u.status = 'active') AS "is_active!",
            -- Same rule as the listing query: never active is NULL, not the
            -- join date. GREATEST ignores NULLs and returns NULL only when
            -- every input is NULL.
            GREATEST(
                MAX(a.created_at),
                pe.last_pe,
                mcp.last_mcp,
                air.last_request
            ) AS "last_active?",
            (COALESCE(COUNT(DISTINCT a.id), 0) + COALESCE(air.request_count, 0))::BIGINT AS "total_events!",
            (SELECT a2.entity_name FROM user_activity a2
             WHERE a2.user_id = u.id AND a2.entity_name IS NOT NULL
             ORDER BY a2.created_at DESC LIMIT 1) AS last_tool,
            0::BIGINT AS "custom_skills_count!",
            NULL::TEXT AS preferred_client,
            COALESCE(pe.prompt_count, 0)::BIGINT AS "prompts!",
            COALESCE(pe.session_count, 0)::BIGINT AS "sessions!",
            COALESCE(bytes.total_bytes, 0)::BIGINT AS "bytes!",
            COALESCE(COUNT(DISTINCT a.id) FILTER (WHERE a.category = 'login'), 0)::BIGINT AS "logins!"
        FROM users u
        LEFT JOIN user_activity a ON a.user_id = u.id
        LEFT JOIN (
            SELECT user_id,
                   COUNT(*) FILTER (WHERE event_type LIKE '%UserPromptSubmit%')::BIGINT AS prompt_count,
                   COUNT(DISTINCT session_id)::BIGINT AS session_count,
                   MAX(created_at) AS last_pe
            FROM plugin_usage_events GROUP BY user_id
        ) pe ON pe.user_id = u.id
        LEFT JOIN (
            SELECT user_id,
                   (COALESCE(SUM(content_input_bytes), 0) + COALESCE(SUM(content_output_bytes), 0))::BIGINT AS total_bytes
            FROM plugin_usage_daily GROUP BY user_id
        ) bytes ON bytes.user_id = u.id
        LEFT JOIN (
            SELECT user_id, MAX(created_at) AS last_mcp
            FROM mcp_tool_executions WHERE user_id IS NOT NULL
            GROUP BY user_id
        ) mcp ON mcp.user_id = u.id
        LEFT JOIN (
            SELECT user_id, MAX(created_at) AS last_request, COUNT(*)::BIGINT AS request_count
            FROM ai_requests GROUP BY user_id
        ) air ON air.user_id = u.id
        WHERE u.id = $1
        GROUP BY u.id, u.created_at, u.name, u.display_name, u.full_name, u.email,
                 u.roles, u.status, pe.prompt_count, pe.session_count,
                 bytes.total_bytes, pe.last_pe, mcp.last_mcp, air.last_request,
                 air.request_count"#,
        user_id.as_str(),
    )
    .fetch_optional(pool)
    .await?;

    let Some(summary) = row else {
        return Ok(None);
    };

    build_user_detail(pool, user_id, summary).await
}

async fn build_user_detail(
    pool: &PgPool,
    user_id: &UserId,
    summary: UserSummary,
) -> Result<Option<crate::types::UserDetail>, sqlx::Error> {
    let recent_activity = activity::queries::list_user_recent_activity(pool, user_id)
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(user_id = %user_id, error = %e, "Failed to load user activity");
            Vec::new()
        });
    let activity_summary = activity::queries::list_user_activity_summary(pool, user_id)
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(user_id = %user_id, error = %e, "Failed to load activity summary");
            Vec::new()
        });
    let sessions = list_user_sessions(pool, user_id).await.unwrap_or_else(|e| {
        tracing::warn!(user_id = %user_id, error = %e, "Failed to load user sessions");
        Vec::new()
    });
    let event_type_breakdown = list_user_event_type_breakdown(pool, user_id)
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(user_id = %user_id, error = %e, "Failed to load event type breakdown");
            Vec::new()
        });
    let top_tools = list_user_top_tools(pool, user_id)
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(user_id = %user_id, error = %e, "Failed to load top tools");
            Vec::new()
        });

    // Why: Ok(None) rather than a fallback date. The summary above proves the
    // row existed a moment ago, so its absence here means the account was
    // deleted mid-request; inventing a join date would render a detail page
    // for an account that is gone.
    let Some(created_at) = sqlx::query_scalar!(
        "SELECT created_at FROM users WHERE id = $1",
        user_id.as_str()
    )
    .fetch_optional(pool)
    .await?
    else {
        return Ok(None);
    };

    Ok(Some(crate::types::UserDetail {
        user_id: summary.user_id,
        display_name: summary.display_name,
        email: summary.email,
        roles: summary.roles,
        is_active: summary.is_active,
        last_active: summary.last_active,
        total_events: summary.total_events,
        custom_skills_count: summary.custom_skills_count,
        preferred_client: summary.preferred_client,
        created_at,
        recent_activity,
        activity_summary,
        sessions,
        event_type_breakdown,
        top_tools,
    }))
}

pub async fn list_user_sessions(
    pool: &PgPool,
    user_id: &UserId,
) -> Result<Vec<UserSession>, sqlx::Error> {
    let rows = sqlx::query_as!(
        UserSessionRow,
        r#"SELECT
            session_id as "session_id!",
            started_at,
            total_events::BIGINT as "total_events!",
            tool_uses::BIGINT as "tool_uses!",
            prompts::BIGINT as "prompts!",
            errors::BIGINT as "errors!",
            COALESCE(content_input_bytes, 0)::BIGINT as "content_input_bytes!",
            COALESCE(content_output_bytes, 0)::BIGINT as "content_output_bytes!",
            COALESCE(subagent_spawns, 0)::BIGINT as "subagent_spawns!"
        FROM plugin_session_summaries
        WHERE user_id = $1
        ORDER BY COALESCE(started_at, created_at) DESC
        LIMIT 20"#,
        user_id.as_str(),
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(UserSession::from).collect())
}

struct UserSessionRow {
    session_id: String,
    started_at: Option<chrono::DateTime<chrono::Utc>>,
    total_events: i64,
    tool_uses: i64,
    prompts: i64,
    errors: i64,
    content_input_bytes: i64,
    content_output_bytes: i64,
    subagent_spawns: i64,
}

impl From<UserSessionRow> for UserSession {
    fn from(row: UserSessionRow) -> Self {
        Self {
            session_id: SessionId::new(row.session_id),
            started_at: row.started_at,
            total_events: row.total_events,
            tool_uses: row.tool_uses,
            prompts: row.prompts,
            errors: row.errors,
            content_input_bytes: row.content_input_bytes,
            content_output_bytes: row.content_output_bytes,
            subagent_spawns: row.subagent_spawns,
        }
    }
}

pub async fn list_user_event_type_breakdown(
    pool: &PgPool,
    user_id: &UserId,
) -> Result<Vec<EventTypeCount>, sqlx::Error> {
    sqlx::query_as!(
        EventTypeCount,
        r#"SELECT
            event_type as "event_type!",
            SUM(event_count)::BIGINT as "count!"
        FROM plugin_usage_daily
        WHERE user_id = $1
        GROUP BY event_type
        ORDER BY 2 DESC"#,
        user_id.as_str(),
    )
    .fetch_all(pool)
    .await
}

pub async fn list_user_top_tools(
    pool: &PgPool,
    user_id: &UserId,
) -> Result<Vec<ToolUsageCount>, sqlx::Error> {
    sqlx::query_as!(
        ToolUsageCount,
        r#"SELECT
            tool_name as "tool_name!",
            SUM(event_count)::BIGINT as "count!"
        FROM plugin_usage_daily
        WHERE user_id = $1 AND tool_name IS NOT NULL AND tool_name != ''
        GROUP BY tool_name
        ORDER BY 2 DESC
        LIMIT 10"#,
        user_id.as_str(),
    )
    .fetch_all(pool)
    .await
}
