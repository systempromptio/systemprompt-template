//! The members directory: every member the caller may see and message.

use axum::extract::{Query, State};
use axum::{Extension, Json};
use systemprompt::models::RequestContext;

use super::MessagingState;
use crate::MessagingError;
use crate::directory::{MemberPage, PeopleQuery};

pub(super) async fn list(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
    Query(query): Query<PeopleQuery>,
) -> Result<Json<MemberPage>, MessagingError> {
    Ok(Json(
        state.service().people(req_ctx.user_id(), &query).await?,
    ))
}
