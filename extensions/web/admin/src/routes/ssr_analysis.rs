//! Analysis routes: conversations, skills, marketplace versions and the
//! publication decisions taken from a marketplace's Distribution view.
//!
//! Every page is `/analysis/<noun>` with the entity's identity as the next
//! segment — the Platform section's `/<noun>/{id}` shape, one level in.

#[cfg(feature = "mcp")]
use crate::handlers;
use crate::repositories::AdminRepositories;
use axum::Router;
#[cfg(feature = "mcp")]
use axum::routing::{get, post};
use std::sync::Arc;

pub(super) fn routes() -> Router<Arc<AdminRepositories>> {
    let routes = Router::new();
    #[cfg(feature = "mcp")]
    let routes = routes.merge(catalog_analysis_routes());
    #[cfg(feature = "agents")]
    let routes = routes.merge(conversation_analysis_routes());
    routes
}

#[cfg(feature = "mcp")]
fn catalog_analysis_routes() -> Router<Arc<AdminRepositories>> {
    Router::new()
        .route(
            "/analysis/inventory/sync",
            post(handlers::ssr::analysis::inventory_actions::sync_inventory),
        )
        .route(
            "/analysis/inventory/{entry_id}/bind",
            post(handlers::ssr::analysis::inventory_actions::bind),
        )
        .route(
            "/analysis/revisions/{id}",
            get(handlers::ssr::analysis::revisions::revision_page),
        )
        .route(
            "/analysis/publications/review",
            post(handlers::ssr::analysis::lifecycle::review),
        )
        .route(
            "/analysis/publications/withdrawals",
            post(handlers::ssr::analysis::lifecycle::decide_withdrawal),
        )
}

// Why: the report handlers take the inference service as an optional
// extension. The console is built with none, so a report request is queued
// and recorded as failed with that reason instead of faulting on a missing
// extension.
#[cfg(feature = "agents")]
fn conversation_analysis_routes() -> Router<Arc<AdminRepositories>> {
    Router::new()
        .route(
            "/analysis/versions",
            get(handlers::ssr::analysis::marketplace_versions::landing_page),
        )
        .route(
            "/analysis/versions/{marketplace_id}",
            get(handlers::ssr::analysis::marketplace_versions::detail_page),
        )
        .route(
            "/analysis/skills",
            get(handlers::ssr::analysis::skills::page),
        )
        .route(
            "/analysis/skills/{skill}",
            get(handlers::ssr::analysis::skill_page),
        )
        .route(
            "/analysis/conversations",
            get(handlers::ssr::analysis::conversations::page),
        )
        .route(
            "/analysis/reports",
            get(handlers::ssr::analysis::reports::page)
                .post(handlers::ssr::analysis::reports::create),
        )
        .route(
            "/analysis/reports/{id}",
            get(handlers::ssr::analysis::reports::report_page),
        )
        .route(
            "/analysis/reports/{id}/regenerate",
            post(handlers::ssr::analysis::reports::regenerate),
        )
        .route(
            "/analysis/reports/{id}/status",
            get(handlers::ssr::analysis::reports::status),
        )
        .route(
            "/analysis/conversations/judge",
            post(handlers::ssr::analysis::conversations::judge_all),
        )
        .route(
            "/analysis/conversations/{context_id}",
            get(handlers::ssr::analysis::conversation_detail::page),
        )
        .route(
            "/analysis/conversations/{context_id}/judge",
            post(handlers::ssr::analysis::conversation_detail::judge_now),
        )
        .layer(axum::Extension(None::<Arc<systemprompt::ai::AiService>>))
}
