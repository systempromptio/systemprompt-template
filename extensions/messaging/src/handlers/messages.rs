//! Paging, posting, editing and deleting messages, and marking a conversation
//! read.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use systemprompt::models::RequestContext;

use super::MessagingState;
use crate::MessagingError;
use crate::ids::{ChatMessageId, ConversationId};
use crate::models::{
    EditMessage, HistoryQuery, MarkRead, MessagePage, MessageView, PostMessage, ReadState,
};

pub(super) async fn history(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path(id): Path<ConversationId>,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<MessagePage>, MessagingError> {
    let page = state
        .service()
        .history(req_ctx.user_id(), &id, query)
        .await?;
    state
        .service()
        .apply_pending_grants(req_ctx.user_id(), req_ctx.auth_token(), &id)
        .await;
    Ok(Json(page))
}

pub(super) async fn post(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path(id): Path<ConversationId>,
    Json(body): Json<PostMessage>,
) -> Result<(StatusCode, Json<MessageView>), MessagingError> {
    let message = state
        .service()
        .post(req_ctx.user_id(), req_ctx.auth_token(), &id, &body)
        .await?;
    Ok((StatusCode::CREATED, Json(message)))
}

pub(super) async fn edit(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path((id, message_id)): Path<(ConversationId, ChatMessageId)>,
    Json(body): Json<EditMessage>,
) -> Result<Json<MessageView>, MessagingError> {
    let message = state
        .service()
        .edit(req_ctx.user_id(), &id, &message_id, &body.body)
        .await?;
    Ok(Json(message))
}

pub(super) async fn delete(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path((id, message_id)): Path<(ConversationId, ChatMessageId)>,
) -> Result<StatusCode, MessagingError> {
    state
        .service()
        .delete(req_ctx.user_id(), &id, &message_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn mark_read(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path(id): Path<ConversationId>,
    Json(body): Json<MarkRead>,
) -> Result<Json<ReadState>, MessagingError> {
    Ok(Json(
        state
            .service()
            .mark_read(req_ctx.user_id(), &id, body.seq)
            .await?,
    ))
}
