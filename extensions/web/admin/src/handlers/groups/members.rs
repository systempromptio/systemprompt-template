//! `/groups/{id}/members` — who is in a group, and the manual half of it.
//!
//! Reading works for every group including `unassigned`, whose membership the
//! `user_groups` view derives. Writing does not: a derived member has no row
//! to add or remove, and a directory-sourced one would reappear at the next
//! sign-in, so both are refused with a 409 that says which.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use systemprompt::identifiers::UserId;
use systemprompt_web_shared::GroupId;

use crate::error::AdminResult;
use crate::types::UserContext;
use crate::types::groups::{AddGroupMemberRequest, GroupMemberRow};

use super::refuse_system_write;
use crate::repositories::AdminRepositories;

#[derive(Debug, Serialize)]
pub(crate) struct ListGroupMembersResponse {
    pub group_id: GroupId,
    pub members: Vec<GroupMemberRow>,
}

pub(crate) async fn list_group_members_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path(group_id): Path<GroupId>,
) -> AdminResult<Response> {
    let members = repos.groups.list_group_members(&group_id).await?;
    Ok(Json(ListGroupMembersResponse { group_id, members }).into_response())
}

pub(crate) async fn add_group_member_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Extension(user_ctx): Extension<UserContext>,
    Path(group_id): Path<GroupId>,
    Json(body): Json<AddGroupMemberRequest>,
) -> AdminResult<Response> {
    refuse_system_write(&repos, &group_id).await?;
    repos
        .groups
        .insert_group_member(
            &group_id,
            &body.user_id,
            &user_ctx.user_id,
            body.valid_until,
        )
        .await?;
    repos.scope.recompute_scope_defaults().await?;
    Ok((StatusCode::CREATED, ()).into_response())
}

pub(crate) async fn remove_group_member_handler(
    State(repos): State<Arc<AdminRepositories>>,
    Path((group_id, user_id)): Path<(GroupId, String)>,
) -> AdminResult<Response> {
    refuse_system_write(&repos, &group_id).await?;
    repos
        .groups
        .delete_group_member(&group_id, &UserId::new(user_id))
        .await?;
    repos.scope.recompute_scope_defaults().await?;
    Ok((StatusCode::NO_CONTENT, ()).into_response())
}
