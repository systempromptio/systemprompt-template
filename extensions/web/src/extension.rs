//! The `WebExtension` value and its lazily-loaded configuration handles.
//!
//! Config loading lives in `systemprompt_web_site::config_loader`, beside
//! the types it deserialises; this type only fronts it for the `Extension`
//! impl in `extension_impl`.

use std::sync::Arc;

use crate::SkillsPageConfig;
use crate::config::BlogConfigValidated;
use crate::homepage::HomepageConfig;
use crate::navigation::NavigationConfig;
use systemprompt_web_shared::HostContext;
use systemprompt_web_site::config_loader;

use systemprompt::extension::prelude::*;

#[derive(Debug, Default, Clone, Copy)]
pub struct WebExtension;

impl WebExtension {
    pub const PREFIX: &'static str = "web";

    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    // Why: a load failure is logged and treated as "no config", so link
    // generation and the content APIs still mount.
    #[must_use]
    pub fn blog_config(host: &HostContext) -> Option<Arc<BlogConfigValidated>> {
        match BlogConfigValidated::load_or_none(host.services_dir()) {
            Ok(config) => config,
            Err(error) => {
                tracing::error!(
                    error = %error,
                    "Blog config error: link generation and content APIs will run unconfigured"
                );
                None
            },
        }
    }

    #[must_use]
    pub fn navigation_config(host: &HostContext) -> Option<Arc<NavigationConfig>> {
        config_loader::navigation_config(host)
    }

    #[must_use]
    pub fn homepage_config(host: &HostContext) -> Option<Arc<HomepageConfig>> {
        config_loader::homepage_config(host)
    }

    #[must_use]
    pub fn skills_page_config(host: &HostContext) -> Option<Arc<SkillsPageConfig>> {
        config_loader::skills_page_config(host)
    }

    #[must_use]
    pub fn adfs_config(host: &HostContext) -> Option<Arc<systemprompt_web_admin::AdfsConfig>> {
        config_loader::adfs_config(host)
    }
}

register_extension!(WebExtension);
