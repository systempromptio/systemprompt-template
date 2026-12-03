//! Listing, creating and opening conversations, channel membership and unread
//! counts.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use systemprompt::identifiers::UserId;
use systemprompt::models::RequestContext;

use super::MessagingState;
use crate::MessagingError;
use crate::ids::ConversationId;
use crate::models::{AddMember, ConversationList, ConversationView, CreateConversation, UnreadCounts};

pub(super) async fn list(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
) -> Result<Json<ConversationList>, MessagingError> {
    Ok(Json(state.service().list(req_ctx.user_id()).await?))
}

pub(super) async fn create(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Json(body): Json<CreateConversation>,
) -> Result<(StatusCode, Json<ConversationView>), MessagingError> {
    let view = state.service().create(req_ctx.user_id(), body).await?;
    Ok((StatusCode::CREATED, Json(view)))
}

pub(super) async fn show(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path(id): Path<ConversationId>,
) -> Result<Json<ConversationView>, MessagingError> {
    Ok(Json(state.service().conversation(req_ctx.user_id(), &id).await?))
}

pub(super) async fn add_member(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path(id): Path<ConversationId>,
    Json(body): Json<AddMember>,
) -> Result<Json<ConversationView>, MessagingError> {
    let view = state
        .service()
        .add_member(req_ctx.user_id(), req_ctx.auth_token(), &id, &body.user_id)
        .await?;
    Ok(Json(view))
}

pub(super) async fn remove_member(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path((id, target)): Path<(ConversationId, UserId)>,
) -> Result<StatusCode, MessagingError> {
    state
        .service()
        .remove_member(req_ctx.user_id(), &id, &target)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn unread(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
) -> Result<Json<UnreadCounts>, MessagingError> {
    Ok(Json(state.service().unread(req_ctx.user_id()).await?))
}
