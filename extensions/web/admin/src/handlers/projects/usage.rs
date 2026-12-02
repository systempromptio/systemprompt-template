//! `/projects/{id}/usage` — what a project's members spent and ran.
//!
//! The group response minus the tool leaderboard: tools are entitled through
//! groups, so a project's tool mix answers a question nobody asks of a
//! project. The window presets are shared with the group handler so one
//! bookmark shape works on both screens, and so are the queries themselves.

use std::sync::Arc;
use systemprompt_web_shared::ProjectId;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::error::AdminResult;
use crate::repositories::people_usage::breakdown::{ModelUsageRow, SkillUsageRow};
use crate::repositories::people_usage::{DailyRequests, LEADERBOARD_LIMIT};
use crate::repositories::scope::{Attribution, ScopeQuery, ScopeTarget};
use crate::types::groups::GroupUsageSummary;

use super::super::groups::usage::{UsageQuery, window_days};
use crate::repositories::AdminRepositories;

#[derive(Debug, Serialize)]
pub(crate) struct ProjectUsageResponse {
    pub project_id: ProjectId,
    pub range: String,
    pub summary: GroupUsageSummary,
    pub top_models: Vec<ModelUsageRow>,
    pub top_skills: Vec<SkillUsageRow>,
    pub daily: Vec<DailyRequests>,
}

pub(crate) async fn get_project_usage_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(project_id): Path<ProjectId>,
    Query(query): Query<UsageQuery>,
) -> AdminResult<Response> {
    let (range, days) = window_days(query.range.as_deref());
    let usage = repos
        .people_usage
        .get_scope_usage(&ScopeQuery::new(
            ScopeTarget::Project(&project_id),
            Attribution::Member,
            days,
        ))
        .await?;
    let top_models = repos
        .people_usage
        .list_scope_top_models(
            &ScopeQuery::new(ScopeTarget::Project(&project_id), Attribution::Member, days),
            LEADERBOARD_LIMIT,
        )
        .await?;
    let top_skills = repos
        .people_usage
        .list_scope_top_skills(
            &ScopeQuery::new(ScopeTarget::Project(&project_id), Attribution::Member, days),
            LEADERBOARD_LIMIT,
        )
        .await?;
    let daily = repos
        .people_usage
        .list_daily_requests(&ScopeQuery::new(
            ScopeTarget::Project(&project_id),
            Attribution::Member,
            days,
        ))
        .await?;
    Ok(Json(ProjectUsageResponse {
        project_id,
        range,
        summary: GroupUsageSummary {
            requests: usage.requests,
            tokens: usage.tokens,
            cost_microdollars: usage.cost_microdollars,
            active_users: usage.active_members,
        },
        top_models,
        top_skills,
        daily,
    })
    .into_response())
}
