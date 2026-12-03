//! Listing, creating and opening conversations, channel membership and unread
//! counts.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use systemprompt::models::RequestContext;

use super::MessagingState;
use crate::MessagingError;
use crate::ids::ConversationId;
use crate::models::{
    AddMember, ChannelList, ConversationList, ConversationView, CreateConversation, Directory,
    DirectoryQuery, RefillTurns, UnreadCounts,
};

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
    Ok(Json(
        state.service().conversation(req_ctx.user_id(), &id).await?,
    ))
}

pub(super) async fn add_member(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path(id): Path<ConversationId>,
    Json(body): Json<AddMember>,
) -> Result<Json<ConversationView>, MessagingError> {
    let view = state
        .service()
        .add_member(req_ctx.user_id(), req_ctx.auth_token(), &id, body.member)
        .await?;
    Ok(Json(view))
}

pub(super) async fn remove_member(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path((id, target)): Path<(ConversationId, String)>,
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

pub(super) async fn join(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path(id): Path<ConversationId>,
) -> Result<Json<ConversationView>, MessagingError> {
    Ok(Json(
        state
            .service()
            .join(req_ctx.user_id(), req_ctx.auth_token(), &id)
            .await?,
    ))
}

pub(super) async fn refill_turns(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path(id): Path<ConversationId>,
    Json(body): Json<RefillTurns>,
) -> Result<Json<ConversationView>, MessagingError> {
    Ok(Json(
        state
            .service()
            .refill_turns(req_ctx.user_id(), &id, body)
            .await?,
    ))
}

pub(super) async fn directory(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Query(query): Query<DirectoryQuery>,
) -> Result<Json<Directory>, MessagingError> {
    Ok(Json(
        state
            .service()
            .directory(req_ctx.user_id(), query.query.as_deref())
            .await?,
    ))
}

pub(super) async fn channels(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
) -> Result<Json<ChannelList>, MessagingError> {
    Ok(Json(state.service().channels(req_ctx.user_id()).await?))
}
