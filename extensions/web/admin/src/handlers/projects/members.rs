//! `/projects/{id}/members` — who is attributed to a project.
//!
//! The same two-writer rule groups have: the directory replaces its own rows
//! at every sign-in, so only the manual half can be removed here and a
//! directory-sourced member is refused with a 409 pointing at AD.

use std::sync::Arc;
use systemprompt_web_shared::ProjectId;

use axum::Json;
use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use systemprompt::identifiers::UserId;

use crate::error::AdminResult;
use crate::types::UserContext;
use crate::types::projects::{AddProjectMemberRequest, ProjectMemberRow};

use super::require_project;
use crate::repositories::AdminRepositories;

#[derive(Debug, Serialize)]
pub(crate) struct ListProjectMembersResponse {
    pub project_id: ProjectId,
    pub members: Vec<ProjectMemberRow>,
}

pub(crate) async fn list_project_members_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(project_id): Path<ProjectId>,
) -> AdminResult<Response> {
    let members = repos.projects.list_project_members(&project_id).await?;
    Ok(Json(ListProjectMembersResponse {
        project_id,
        members,
    })
    .into_response())
}

pub(crate) async fn add_project_member_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Extension(user_ctx): Extension<UserContext>,
    Path(project_id): Path<ProjectId>,
    Json(body): Json<AddProjectMemberRequest>,
) -> AdminResult<Response> {
    require_project(&repos, &project_id).await?;
    repos
        .projects
        .insert_project_member(
            &project_id,
            &body.user_id,
            &user_ctx.user_id,
            body.valid_until,
        )
        .await?;
    repos.scope.recompute_scope_defaults().await?;
    Ok((StatusCode::CREATED, ()).into_response())
}

pub(crate) async fn remove_project_member_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path((project_id, user_id)): Path<(ProjectId, String)>,
) -> AdminResult<Response> {
    repos
        .projects
        .delete_project_member(&project_id, &UserId::new(user_id))
        .await?;
    repos.scope.recompute_scope_defaults().await?;
    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
