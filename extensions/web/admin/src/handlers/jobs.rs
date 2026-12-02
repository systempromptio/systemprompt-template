//! HTTP handlers for inspecting and triggering scheduled jobs.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::response::{IntoResponse, Response};

use crate::error::AdminResult;
use crate::services::jobs_service;

use super::responses::JobsListResponse;
use crate::repositories::AdminRepositories;

pub(crate) async fn list_jobs_handler(
    State(repos): State<Arc<AdminRepositories>>,
) -> AdminResult<Response> {
    let jobs = jobs_service::list_jobs(&repos).await?;
    Ok(Json(JobsListResponse { jobs }).into_response())
}
