//! HTTP handlers for gateway route configuration.
//!
//! Settings (`enabled`, `auth_scheme`, `inference_path_prefix`) still live
//! in the file alone; routes are read from and written to the
//! `gateway_routes` table, and every route write regenerates the file's
//! `routes:` sequence so the next restart dispatches what was saved.

use crate::env::AdminEnv;

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::error::{AdminError, AdminResult};
use crate::handlers::shared;
use crate::repositories;
use crate::repositories::AdminRepositories;
use crate::types::{
    GatewayConfigView, GatewayRouteView, ReorderRoutesRequest, UpdateGatewaySettingsRequest,
};
use axum::Extension;

#[derive(Debug, Serialize)]
pub(crate) struct CreateRouteResponse {
    pub index: usize,
}

// Why: the settings from the file with the routes from the table.
pub(crate) async fn gateway_config_view(
    env: &AdminEnv,
    repos: &AdminRepositories,
) -> AdminResult<GatewayConfigView> {
    let gateway_path = shared::get_gateway_file_path(env);
    let mut config = repositories::config::gateway::get_gateway_config(&gateway_path)
        .map_err(AdminError::internal)?;
    config.routes = repos
        .gateway_routes
        .list_gateway_routes()
        .await?
        .into_iter()
        .map(|r| r.route)
        .collect();
    Ok(config)
}

pub(crate) async fn get_gateway_handler(
    Extension(env): Extension<AdminEnv>,
    State(repos): State<Arc<AdminRepositories>>,
) -> AdminResult<Response> {
    Ok(Json(gateway_config_view(&env, &repos).await?).into_response())
}

pub(crate) async fn update_gateway_settings_handler(
    Extension(env): Extension<AdminEnv>,
    State(repos): State<Arc<AdminRepositories>>,
    Json(body): Json<UpdateGatewaySettingsRequest>,
) -> AdminResult<Response> {
    let gateway_path = shared::get_gateway_file_path(&env);
    repositories::config::gateway::update_gateway_settings(&gateway_path, &body)?;
    Ok(Json(gateway_config_view(&env, &repos).await?).into_response())
}

pub(crate) async fn create_gateway_route_handler(
    Extension(env): Extension<AdminEnv>,
    State(repos): State<Arc<AdminRepositories>>,
    Json(body): Json<GatewayRouteView>,
) -> AdminResult<Response> {
    let gateway_path = shared::get_gateway_file_path(&env);
    let index = repos
        .gateway_routes
        .create_route_entry(&gateway_path, &body)
        .await?;
    Ok((StatusCode::CREATED, Json(CreateRouteResponse { index })).into_response())
}

pub(crate) async fn update_gateway_route_handler(
    Extension(env): Extension<AdminEnv>,
    State(repos): State<Arc<AdminRepositories>>,
    Path(idx): Path<usize>,
    Json(body): Json<GatewayRouteView>,
) -> AdminResult<Response> {
    let gateway_path = shared::get_gateway_file_path(&env);
    repos
        .gateway_routes
        .update_route_at(&gateway_path, idx, &body)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub(crate) async fn delete_gateway_route_handler(
    Extension(env): Extension<AdminEnv>,
    State(repos): State<Arc<AdminRepositories>>,
    Path(idx): Path<usize>,
) -> AdminResult<Response> {
    let gateway_path = shared::get_gateway_file_path(&env);
    repos
        .gateway_routes
        .delete_route_at(&gateway_path, idx)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub(crate) async fn reorder_gateway_routes_handler(
    Extension(env): Extension<AdminEnv>,
    State(repos): State<Arc<AdminRepositories>>,
    Json(body): Json<ReorderRoutesRequest>,
) -> AdminResult<Response> {
    let gateway_path = shared::get_gateway_file_path(&env);
    repos
        .gateway_routes
        .reorder_route_positions(&gateway_path, &body.order)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
