//! Paging, posting, editing and deleting messages, and marking a conversation
//! read.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use systemprompt::models::RequestContext;
use systemprompt::models::auth::caller_actor;

use super::MessagingState;
use crate::MessagingError;
use crate::authorship::posted_by;
use crate::ids::{ChatMessageId, ConversationId};
use crate::models::{EditMessage, HistoryQuery, MarkRead, MessagePage, MessageView, PostMessage, ReadState};
use crate::service::Author;

pub(super) async fn history(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path(id): Path<ConversationId>,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<MessagePage>, MessagingError> {
    Ok(Json(state.service().history(req_ctx.user_id(), &id, query).await?))
}

pub(super) async fn post(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Path(id): Path<ConversationId>,
    Json(body): Json<PostMessage>,
) -> Result<(StatusCode, Json<MessageView>), MessagingError> {
    let message = state
        .service()
        .post(
            Author {
                user: req_ctx.user_id(),
                posted_by: posted_by(&caller_actor(&req_ctx)),
                bearer: req_ctx.auth_token(),
            },
            &id,
            &body,
        )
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
