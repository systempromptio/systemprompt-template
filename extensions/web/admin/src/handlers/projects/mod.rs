//! JSON handlers for the projects surface.
//!
//! Deliberately the same shape as [`super::groups`] without sharing code with
//! it: a project has no system row, no derived membership and no marketplace
//! entitlement, so the two agree on the verbs and on nothing underneath.

use crate::repositories::AdminRepositories;

pub(crate) mod mappings;
pub(crate) mod members;
#[cfg(feature = "gateway")]
pub(crate) mod usage;

use std::sync::Arc;
use systemprompt_web_shared::ProjectId;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::error::{AdminError, AdminResult};
use crate::types::projects::{
    CreateProjectRequest, ProjectRow, ProjectSummary, UpdateProjectRequest,
};

#[derive(Debug, Serialize)]
pub(crate) struct ListProjectsResponse {
    pub projects: Vec<ProjectSummary>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ProjectDetailResponse {
    pub project: ProjectRow,
    pub member_count: i64,
}

pub(crate) async fn list_projects_handler(
    State(repos): State<Arc<AdminRepositories>>,
) -> AdminResult<Response> {
    let projects = repos.projects.list_project_summaries().await?;
    Ok(Json(ListProjectsResponse { projects }).into_response())
}

pub(crate) async fn get_project_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(project_id): Path<ProjectId>,
) -> AdminResult<Response> {
    let project = require_project(&repos, &project_id).await?;
    let member_count = repos.projects.count_project_members(&project_id).await?;
    Ok(Json(ProjectDetailResponse {
        project,
        member_count,
    })
    .into_response())
}

pub(crate) async fn create_project_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Json(body): Json<CreateProjectRequest>,
) -> AdminResult<Response> {
    super::groups::validated_id(body.id.as_str())?;
    if body.name.trim().is_empty() {
        return Err(AdminError::BadRequest("name must not be empty".to_owned()));
    }
    let project = repos.projects.insert_project(&body, "dashboard").await?;
    Ok((StatusCode::CREATED, Json(project)).into_response())
}

pub(crate) async fn update_project_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(project_id): Path<ProjectId>,
    Json(body): Json<UpdateProjectRequest>,
) -> AdminResult<Response> {
    let project = repos.projects.update_project(&project_id, &body).await?;
    Ok(Json(project).into_response())
}

pub(crate) async fn delete_project_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(project_id): Path<ProjectId>,
) -> AdminResult<Response> {
    repos.projects.delete_project(&project_id).await?;
    Ok((StatusCode::NO_CONTENT, ()).into_response())
}

pub(crate) async fn require_project(
    repos: &AdminRepositories,
    project_id: &ProjectId,
) -> AdminResult<ProjectRow> {
    repos
        .projects
        .find_project(project_id)
        .await?
        .ok_or_else(|| AdminError::NotFound(format!("Project {project_id} not found")))
}
