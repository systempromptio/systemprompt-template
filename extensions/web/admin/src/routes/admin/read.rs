//! Read-only administrator API routes.

use std::sync::Arc;

use axum::Router;
use axum::routing::get;

use crate::handlers;
use crate::repositories::AdminRepositories;
use crate::routes::admin_groups;

pub(super) fn build_admin_read_routes_inner(read_pool: &Arc<AdminRepositories>) -> Router {
    let routes = Router::new()
        .route("/dashboard", get(handlers::dashboard_handler))
        .route("/users", get(handlers::list_users_handler))
        .route(
            "/users/{user_id}/detail",
            get(handlers::user_detail_handler),
        )
        .route("/users/{user_id}/usage", get(handlers::user_usage_handler))
        .route("/events", get(handlers::list_events_handler))
        .route("/jobs", get(handlers::list_jobs_handler))
        .route(
            "/access-control",
            get(handlers::access_control::list_access_rules_handler),
        )
        .route(
            "/access-control/users/{user_id}/matrix",
            get(handlers::access_control::user_matrix_handler),
        )
        .route("/sync/status", get(handlers::sync::status_handler))
        .route(
            "/sync/planes/{plane}/drift",
            get(handlers::sync::drift_handler),
        )
        .route(
            "/sync/planes/{plane}/export",
            get(handlers::sync::export_handler),
        )
        .route("/sync/export.zip", get(handlers::sync::export_zip_handler))
        .route(
            "/users/roles",
            get(handlers::gateway_access::list_distinct_roles_handler),
        )
        .route(
            "/users/{user_id}/roles",
            get(handlers::roles::get_user_roles_handler),
        )
        .route(
            "/users/{user_id}/scope-defaults",
            get(handlers::scope_defaults::get_user_scope_defaults_handler),
        )
        .route(
            "/users/search",
            get(handlers::gateway_access::search_users_handler),
        )
        .route(
            "/access-control/entity/{entity_type}/{entity_id}/access",
            get(handlers::entity_access::list_entity_access_handler),
        )
        .route(
            "/access-control/entity-access/all",
            get(handlers::entity_access::list_all_entity_access_handler),
        );
    #[cfg(feature = "gateway")]
    let routes = routes.merge(gateway_read_routes());
    routes
        .merge(admin_groups::group_read_routes())
        .merge(admin_groups::project_read_routes())
        .with_state(Arc::clone(read_pool))
}

#[cfg(feature = "gateway")]
fn gateway_read_routes() -> Router<Arc<AdminRepositories>> {
    Router::new()
        .route("/gateway", get(handlers::get_gateway_handler))
        .route(
            "/gateway/catalog/for-user/{user_id}",
            get(handlers::gateway_catalog::for_user_handler),
        )
        .route(
            "/gateway/acl/detect",
            get(handlers::gateway_catalog::detect_handler),
        )
}
