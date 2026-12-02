//! JSON API, webhook, and secrets routes.

use std::sync::Arc;

use axum::Router;

use systemprompt::users::{UserRepository, UserService};

use super::pools::DbHandles;
use crate::admin;

pub(crate) fn build(db: &DbHandles, settings: &crate::WebSettings) -> Router {
    let admin_api = admin::admin_router(&db.db, &db.read, &db.write, db.owner.clone());
    let users: Arc<dyn systemprompt::traits::UserProvider> =
        Arc::new(UserService::new(Arc::new(UserRepository::new(&db.db))));
    let webhook_api = admin::hooks_webhook_router(&db.write, users);
    let secrets_api = admin::secrets_router(&db.write);
    let bridge_identity = admin::bridge_identity_router(&db.read);
    let router = admin::session_router(&db.read, settings.use_https);
    #[cfg(feature = "mcp")]
    let router = router.merge(admin::connector_api_router(&db.write));
    router
        .merge(bridge_identity)
        .merge(webhook_api)
        .merge(secrets_api)
        .nest("/admin", admin_api)
}

pub(crate) fn share(db: &DbHandles) -> Router {
    admin::share_manifest_router(&db.read)
}
