//! SSR page for instance settings.

use std::sync::Arc;

use crate::error::AdminHtmlResult;
use crate::templates::AdminTemplateEngine;
use crate::types::{MarketplaceContext, UserContext};
use axum::extract::{Extension, State};
use axum::response::Response;

use super::types::{BreadcrumbView, SettingsPageData};
use crate::repositories::AdminRepositories;
use crate::repositories::users::user_settings::UserSettingsInput;

pub(crate) async fn settings_page(
    Extension(user_ctx): Extension<UserContext>,
    Extension(mkt_ctx): Extension<MarketplaceContext>,
    Extension(engine): Extension<AdminTemplateEngine>,
    State(repos): State<Arc<AdminRepositories>>,
) -> AdminHtmlResult<Response> {
    // Why: this one propagates rather than degrading: the form below is bound to
    // these values and `collectFormData()` reads every field back out and PUTs
    // the whole object. Rendering the struct defaults would tell the user their
    // settings had been reset, and the natural response — setting them again —
    // writes those defaults over the real row. It is also the only query on the
    // page, so there is nothing else on screen to look wrong and cue doubt, and
    // nothing is lost by failing.
    let settings = repos.users.find_user_settings(&user_ctx.user_id).await?;

    let settings_view = settings.map_or_else(
        || UserSettingsInput {
            display_name: None,
            avatar_url: None,
            timezone: "UTC".to_owned(),
        },
        |s| UserSettingsInput {
            display_name: s.display_name,
            avatar_url: s.avatar_url,
            timezone: s.timezone,
        },
    );

    let data = SettingsPageData {
        page: "settings",
        title: "Account settings",
        settings: settings_view,
        user_email: user_ctx.email.to_string(),
        user_id: user_ctx.user_id.clone(),
        username: user_ctx.username.clone(),
        breadcrumbs: vec![
            BreadcrumbView::link("Account", "/admin/profile"),
            BreadcrumbView::current("Settings"),
        ],
    };

    Ok(super::render_typed_page(
        &engine, "settings", &data, &user_ctx, &mkt_ctx,
    ))
}
