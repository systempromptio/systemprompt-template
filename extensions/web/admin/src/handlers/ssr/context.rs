//! The shell every admin page renders inside: branding, the signed-in user,
//! marketplace standing, and the per-page help strip, wrapped around the
//! page's own context.

use serde::Serialize;
use systemprompt::identifiers::UserId;
use systemprompt_web_shared::BrandingConfig;

use crate::dashboard::{NavItemView, NavSectionView, PageLinks};
use crate::templates::AdminTemplateEngine;
use crate::types::{MarketplaceContext, UserContext};

use super::ssr_demo_help::demo_help_text;

#[derive(Debug, Serialize)]
pub(crate) struct CurrentUser<'a> {
    user_id: &'a UserId,
    username: &'a str,
    roles: &'a [String],
    is_admin: bool,
    // Why: the sidebar gates read sections on `is_console` and write controls
    // on `is_admin`, so a project manager sees the People pages without
    // seeing the buttons that change them.
    is_console: bool,
    is_platform_admin: bool,
}

impl<'a> From<&'a UserContext> for CurrentUser<'a> {
    fn from(ctx: &'a UserContext) -> Self {
        Self {
            user_id: &ctx.user_id,
            username: &ctx.username,
            roles: &ctx.roles,
            is_admin: ctx.is_admin,
            is_console: ctx.is_console,
            is_platform_admin: ctx.is_platform_admin,
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct BrandingShell<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) branding: Option<&'a BrandingConfig>,
}

#[derive(Debug, Serialize)]
struct NavSectionShell<'a> {
    id: &'a str,
    section_title: &'a str,
    items: Vec<&'a NavItemView>,
}

fn visible_nav(nav: &[NavSectionView], is_console: bool) -> Vec<NavSectionShell<'_>> {
    nav.iter()
        .map(|section| NavSectionShell {
            id: section.id(),
            section_title: section.title(),
            items: section
                .items()
                .iter()
                .filter(|item| is_console || !item.console())
                .collect(),
        })
        .filter(|section| !section.items.is_empty())
        .collect()
}

#[derive(Debug, Serialize)]
pub(crate) struct PageShell<'a, T> {
    #[serde(skip_serializing_if = "Option::is_none")]
    branding: Option<&'a BrandingConfig>,
    current_user: CurrentUser<'a>,
    marketplace: &'a MarketplaceContext,
    page_stats: [(); 0],
    #[serde(skip_serializing_if = "Option::is_none")]
    demo_help: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    demo_help_url: Option<String>,
    // Why: the shell decides this, not the page. Every AI-activity page shares
    // one scope contract, and a page author who forgot the flag would silently
    // lose the control — so it is derived from the page id in one place.
    scope_selector: bool,
    // Why: the sidebar states which release is serving the page. The workspace
    // version is inherited by every crate from the release pin, so this crate's
    // own is the release version and cannot drift from it.
    app_version: &'static str,
    // Why: the sidebar's count of access-control entities where code and the
    // database disagree and nobody has decided yet. Console viewers only.
    access_attention: usize,
    nav_sections: Vec<NavSectionShell<'a>>,
    pages: PageLinks,
    #[serde(flatten)]
    page: &'a T,
}

impl<'a, T: Serialize> PageShell<'a, T> {
    pub(crate) fn new(
        engine: &'a AdminTemplateEngine,
        user_ctx: &'a UserContext,
        mkt_ctx: &'a MarketplaceContext,
        page_id: Option<&str>,
        page: &'a T,
    ) -> Self {
        let help = page_id.map(demo_help_text);
        Self {
            branding: engine.branding(),
            current_user: CurrentUser::from(user_ctx),
            marketplace: mkt_ctx,
            page_stats: [],
            demo_help: help.map(|(text, _)| text),
            // Why: the help table names a topic, not a page. Topics with no
            // documentation behind them resolve to `None` and the template
            // then draws no icon — the alternative, which shipped, was an icon
            // on 63 pages that opened a 404.
            demo_help_url: help
                .and_then(|(_, topic)| crate::types::doc_links::documentation_url(topic)),
            scope_selector: takes_scope_selector(page_id),
            app_version: env!("CARGO_PKG_VERSION"),
            access_attention: if user_ctx.is_console {
                crate::repositories::sync::attention::access_attention()
            } else {
                0
            },
            nav_sections: visible_nav(engine.dashboard().nav(), user_ctx.is_console),
            pages: PageLinks,
            page,
        }
    }
}

// Why: the AI-activity listings, the pages whose rows a scope and a time range
// narrow. Detail pages are absent on purpose: one row is already the narrowest
// scope there is, and a filter above it would do nothing.
const SCOPED_PAGES: [&str; 5] = [
    "analytics-dashboard",
    "requests",
    "sessions",
    "traces",
    "contexts",
];

fn takes_scope_selector(page_id: Option<&str>) -> bool {
    page_id.is_some_and(|id| SCOPED_PAGES.contains(&id))
}
