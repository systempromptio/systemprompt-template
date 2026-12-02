//! `/groups/{id}/usage` — what this group's members spent and ran.
//!
//! One response rather than five endpoints: the group page renders the whole
//! thing at once, and splitting it would make five round trips to draw one
//! screen. The window is a preset day count because that is what the screen
//! offers.
//!
//! The queries are the shared people-container rollups, so this endpoint and
//! the server-rendered group page cannot disagree about a number.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use crate::error::AdminResult;
use crate::repositories::AdminRepositories;
#[cfg(feature = "mcp")]
use crate::repositories::people_usage::breakdown::ToolUsageRow;
use crate::repositories::people_usage::breakdown::{ModelUsageRow, SkillUsageRow};
use crate::repositories::people_usage::{DailyRequests, LEADERBOARD_LIMIT};
use crate::repositories::scope::{Attribution, ScopeQuery, ScopeTarget};
use crate::types::groups::GroupUsageSummary;
use systemprompt_web_shared::GroupId;

#[derive(Debug, Deserialize)]
pub(crate) struct UsageQuery {
    pub range: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct GroupUsageResponse {
    pub group_id: GroupId,
    pub range: String,
    pub summary: GroupUsageSummary,
    pub top_models: Vec<ModelUsageRow>,
    pub top_skills: Vec<SkillUsageRow>,
    #[cfg(feature = "mcp")]
    pub top_tools: Vec<ToolUsageRow>,
    pub daily: Vec<DailyRequests>,
}

// Why: an unrecognised range is 30 days rather than a 400. The value comes
// from a query string the dashboard writes, and a stale bookmark should draw
// the default view, not an error page.
pub(crate) fn window_days(range: Option<&str>) -> (String, i32) {
    match range {
        Some("7d") => ("7d".to_owned(), 7),
        Some("90d") => ("90d".to_owned(), 90),
        _ => ("30d".to_owned(), 30),
    }
}

pub(crate) async fn get_group_usage_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(group_id): Path<GroupId>,
    Query(query): Query<UsageQuery>,
) -> AdminResult<Response> {
    let (range, days) = window_days(query.range.as_deref());
    let usage = repos
        .people_usage
        .get_scope_usage(&ScopeQuery::new(
            ScopeTarget::Group(&group_id),
            Attribution::Member,
            days,
        ))
        .await?;
    let top_models = repos
        .people_usage
        .list_scope_top_models(
            &ScopeQuery::new(ScopeTarget::Group(&group_id), Attribution::Member, days),
            LEADERBOARD_LIMIT,
        )
        .await?;
    let top_skills = repos
        .people_usage
        .list_scope_top_skills(
            &ScopeQuery::new(ScopeTarget::Group(&group_id), Attribution::Member, days),
            LEADERBOARD_LIMIT,
        )
        .await?;
    #[cfg(feature = "mcp")]
    let top_tools = repos
        .people_usage
        .list_scope_top_tools(
            &ScopeQuery::new(ScopeTarget::Group(&group_id), Attribution::Member, days),
            LEADERBOARD_LIMIT,
        )
        .await?;
    let daily = repos
        .people_usage
        .list_daily_requests(&ScopeQuery::new(
            ScopeTarget::Group(&group_id),
            Attribution::Member,
            days,
        ))
        .await?;
    Ok(Json(GroupUsageResponse {
        group_id,
        range,
        summary: GroupUsageSummary {
            requests: usage.requests,
            tokens: usage.tokens,
            cost_microdollars: usage.cost_microdollars,
            active_users: usage.active_members,
        },
        top_models,
        top_skills,
        #[cfg(feature = "mcp")]
        top_tools,
        daily,
    })
    .into_response())
}
