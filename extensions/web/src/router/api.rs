//! JSON API, webhook, and secrets routes.

use std::sync::Arc;

use axum::Router;
use axum::routing::post;

use systemprompt::oauth::SessionCreationService;
use systemprompt_web_shared::HostContext;

use super::pools::DbHandles;
use crate::extension::WebExtension;
use crate::{admin, api};

pub(crate) fn build(
    db: &DbHandles,
    host: &HostContext,
    session_service: &Arc<SessionCreationService>,
) -> Router {
    let admin_api = admin::admin_router(
        host,
        &db.db,
        Arc::clone(&db.read),
        &db.write,
        db.owner.clone(),
    );
    let webhook_api =
        admin::hooks_webhook_router(host, Arc::clone(&db.write), Arc::clone(session_service));
    let secrets_api = admin::secrets_router(host, Arc::clone(&db.write));
    let bridge_identity = admin::bridge_identity_router(host, Arc::clone(&db.read));
    let links_router = api::router(Arc::clone(&db.read), WebExtension::blog_config(host));

    Router::new()
        .route(
            "/auth/session",
            post(api::auth::set_session).delete(api::auth::clear_session),
        )
        .merge(links_router)
        .merge(bridge_identity)
        .merge(admin::connector_api_router(host, Arc::clone(&db.write)))
        .merge(webhook_api)
        .merge(secrets_api)
        .nest("/admin", admin_api)
}

pub(crate) fn share(db: &DbHandles, host: &HostContext) -> Router {
    admin::share_manifest_router(host, Arc::clone(&db.read))
}
