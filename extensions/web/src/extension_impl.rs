//! `Extension` trait implementation for `WebExtension`.
//!
//! The wiring seam: every schema, migration, seed, job, subject provider,
//! gateway guard and content provider the five web sibling crates expose is
//! contributed here, once, by `contribute`.

use std::sync::Arc;

use systemprompt_content as _;
use systemprompt_marketplace as _;
use systemprompt_security as _;
use systemprompt_users as _;

use systemprompt::content::contract::ContentSlot;
use systemprompt::extension::prelude::*;
use systemprompt_web_admin::gateway_entitlement::RouteEntitlementGuard;

use crate::SkillsPagePrerenderer;
use crate::assets::web_assets;
use crate::homepage::{HomepagePageDataProvider, HomepagePrerenderer};
use crate::navigation::NavigationPageDataProvider;
use crate::schemas::{migrations, schema_definitions};
use systemprompt_web_site::config_loader;

use crate::extension::WebExtension;

impl Extension for WebExtension {
    fn metadata(&self) -> ExtensionMetadata {
        ExtensionMetadata {
            id: "web",
            name: "Web Content & Navigation",
            version: env!("CARGO_PKG_VERSION"),
        }
    }

    fn contribute(&self, c: &mut Contributions<'_>) -> Result<(), ContributionError> {
        for schema in schema_definitions() {
            c.schema(schema);
        }
        c.migrations(migrations())
            .seed(Seed::new(
                "admin_oauth_client",
                include_str!("../schema/seeds/admin_oauth_client.sql"),
            ))
            .seed(Seed::new(
                "marketplace_plans",
                include_str!("../schema/seeds/marketplace_plans.sql"),
            ))
            .seed(Seed::new(
                "groups_projects",
                include_str!("../schema/seeds/groups_projects.sql"),
            ));
        for table in [
            "managed_installation_receipts",
            "managed_publications",
            "managed_resources",
            "markdown_content",
            "mcp_tool_executions",
            "users",
        ] {
            c.cross_table(table);
        }
        c.site_auth(SiteAuthConfig {
            login_path: "/admin/login",
            protected_prefixes: &["/admin", "/bridge-auth"],
            public_prefixes: &["/admin/login", "/admin/auth/adfs"],
            required_scope: "user",
        })
        .asset_with(|paths: &dyn AssetPaths| {
            let mut assets = web_assets(paths);
            assets.extend(crate::admin::assets::admin_assets(paths));
            assets
        })
        .gateway_guard(|_r: &Resolved<'_>| {
            let guard: Arc<dyn GatewayRequestGuard> = Arc::new(RouteEntitlementGuard);
            Ok(guard)
        });
        crate::admin::authz::contribute_subject_attributes(c);
        crate::jobs::contribute_jobs(c);
        contribute_content(c);
        Ok(())
    }
}

fn contribute_content(c: &mut Contributions<'_>) {
    let content = c.slot::<ContentSlot>();
    if let Some(nav_config) = WebExtension::navigation_config() {
        let branding = config_loader::branding_config();
        let provider: Arc<dyn PageDataProvider> =
            Arc::new(NavigationPageDataProvider::new(nav_config).with_branding(branding));
        content.page_data_provider(provider);
    }
    if let Some(config) = WebExtension::homepage_config() {
        content.page_data_provider(Arc::new(HomepagePageDataProvider::new(Arc::clone(&config))));
        content.page_prerenderer(Arc::new(HomepagePrerenderer::new(config)));
    }
    if let Some(config) = WebExtension::skills_page_config() {
        content.page_prerenderer(Arc::new(SkillsPagePrerenderer::new(config)));
    }
    for provider in crate::shared::registry::page_data_providers() {
        content.page_data_provider(provider);
    }
    for provider in crate::shared::registry::content_data_providers() {
        content.content_data_provider(provider);
    }
    for renderer in crate::shared::registry::component_renderers() {
        content.component_renderer(renderer);
    }
    for extender in crate::shared::registry::template_data_extenders() {
        content.template_data_extender(extender);
    }
}
