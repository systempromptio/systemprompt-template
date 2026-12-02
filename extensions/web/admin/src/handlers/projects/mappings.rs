//! `/projects/{id}/ad-mappings` — which AD groups attribute their members to
//! this project.
//!
//! On the platform tier for the same reason the group mappings are: this is
//! what the directory grants, not what one admin arranges.

use std::sync::Arc;
use systemprompt_web_shared::ProjectId;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::error::{AdminError, AdminResult};
use crate::types::groups::AddAdMappingRequest;
use crate::types::projects::ProjectAdMappingRow;

use super::require_project;
use crate::repositories::AdminRepositories;

#[derive(Debug, Serialize)]
pub(crate) struct ListProjectAdMappingsResponse {
    pub project_id: ProjectId,
    pub mappings: Vec<ProjectAdMappingRow>,
}

pub(crate) async fn list_project_ad_mappings_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(project_id): Path<ProjectId>,
) -> AdminResult<Response> {
    let mappings = repos.projects.list_project_ad_mappings(&project_id).await?;
    Ok(Json(ListProjectAdMappingsResponse {
        project_id,
        mappings,
    })
    .into_response())
}

pub(crate) async fn add_project_ad_mapping_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(project_id): Path<ProjectId>,
    Json(body): Json<AddAdMappingRequest>,
) -> AdminResult<Response> {
    require_project(&repos, &project_id).await?;
    let ad_group = body.ad_group.trim();
    if ad_group.is_empty() {
        return Err(AdminError::BadRequest(
            "ad_group must not be empty".to_owned(),
        ));
    }
    repos
        .projects
        .insert_project_ad_mapping(&project_id, ad_group, "dashboard")
        .await?;
    Ok((StatusCode::CREATED, ()).into_response())
}

pub(crate) async fn delete_project_ad_mapping_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path((project_id, ad_group)): Path<(ProjectId, String)>,
) -> AdminResult<Response> {
    repos
        .projects
        .delete_project_ad_mapping(&project_id, &ad_group)
        .await?;
    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
