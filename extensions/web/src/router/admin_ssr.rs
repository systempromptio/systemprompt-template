//! Server-rendered admin dashboard router.

use std::sync::Arc;

use axum::Router;

use super::pools::DbHandles;
use systemprompt_web_shared::config_loader;

use crate::admin;

pub(crate) struct SsrRouters {
    pub admin: Router,
    pub bridge_auth: Router,
}

pub(crate) fn build(
    db: &DbHandles,
    settings: &crate::WebSettings,
    dashboard: Arc<admin::dashboard::ConsoleDashboard>,
    sign_in: admin::SignInOptions,
) -> Option<SsrRouters> {
    let admin_dir = settings.admin_template_dir.clone();
    let branding = config_loader::branding_config(&settings.services_path);
    let engine = admin::templates::AdminTemplateEngine::new(&admin_dir)
        .map_err(|e| tracing::error!(error = %e, "Failed to initialize admin template engine"))
        .ok()?
        .with_branding(branding)
        .with_dashboard(dashboard);
    Some(SsrRouters {
        bridge_auth: admin::bridge_auth_ssr_router(&db.read, engine.clone()),
        admin: admin::admin_ssr_router(
            &db.db,
            &db.read,
            db.owner.clone(),
            admin::AdminSsrShell { engine, sign_in },
        ),
    })
}
