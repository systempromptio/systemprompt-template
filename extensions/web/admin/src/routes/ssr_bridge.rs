//! Server-rendered routes for the bridge authentication flow.

use std::sync::Arc;

use axum::routing::{get, post};
use axum::{Extension, Router, middleware as axum_middleware};
use sqlx::PgPool;
use systemprompt_web_shared::HostContext;
use tower_http::normalize_path::NormalizePathLayer;

use super::super::templates::AdminTemplateEngine;
use super::super::{handlers, middleware};

pub fn bridge_auth_ssr_router(
    host: &HostContext,
    pool: Arc<PgPool>,
    engine: AdminTemplateEngine,
) -> Router {
    let inner = Router::new()
        .route("/setup", get(handlers::ssr::bridge_setup_page))
        .route("/device-link", get(handlers::ssr::device_link_page))
        .route(
            "/device-link/approve",
            post(handlers::ssr::device_link_approve),
        )
        .route("/device-link/deny", post(handlers::ssr::device_link_deny))
        .layer(Extension(engine))
        .layer(axum_middleware::from_fn_with_state(
            Arc::clone(&pool),
            middleware::marketplace_context_middleware,
        ))
        .layer(axum_middleware::from_fn(
            middleware::require_user_middleware,
        ))
        .layer(axum_middleware::from_fn_with_state(
            Arc::clone(&pool),
            middleware::user_context_middleware,
        ))
        .with_state(pool);

    Router::new()
        .fallback_service(
            tower::ServiceBuilder::new()
                .layer(NormalizePathLayer::trim_trailing_slash())
                .service(inner),
        )
        .layer(Extension(host.clone()))
}
