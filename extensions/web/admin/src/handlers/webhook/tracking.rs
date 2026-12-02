//! Session and activity tracking driven by webhook events.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::env::AdminEnv;
use crate::error::{AdminError, AdminResult};
use crate::types::webhook::{StatusLineIngest, StatusLinePayload, StatusLineQuery};
use axum::Extension;

use super::helpers::authenticate_webhook;
use crate::repositories::AdminRepositories;

pub(crate) async fn track_statusline_event(
    Extension(env): Extension<AdminEnv>,
    State(repos): State<Arc<AdminRepositories>>,
    headers: HeaderMap,
    Query(query): Query<StatusLineQuery>,
    Json(payload): Json<StatusLinePayload>,
) -> AdminResult<Response> {
    let user_id = authenticate_webhook(&env, &headers).await?;
    let ingest = StatusLineIngest::try_from((query, payload))
        .map_err(|rejection| AdminError::invalid("status line", rejection))?;

    let snapshot = ingest.snapshot(&user_id);
    repos
        .dashboard
        .upsert_session_cost_snapshot(&snapshot)
        .await?;
    repos
        .dashboard
        .set_session_summary_tokens(&snapshot)
        .await?;

    Ok(StatusCode::NO_CONTENT.into_response())
}
