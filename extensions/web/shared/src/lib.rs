//! Shared types for the web extension siblings.
//!
//! No business logic — only the cross-cutting primitives the other web
//! crates need to agree on:
//!
//! - [`asset_jobs`] — the console asset jobs every flavour contributes.
//! - [`config_loader`] — the branding loader and the section readers the site
//!   and the console load their own config through.
//! - [`config`] / [`config_errors`] — typed YAML schemas with
//!   `#[serde(deny_unknown_fields)]` plus the error type that surfaces
//!   misconfigurations at startup.
//! - [`BrandingConfig`] — branding fields parsed from
//!   `services/web/config.yaml`.
//! - [`html_escape`] — escape helper for template-bound strings.

pub mod asset_jobs;
pub mod config;
pub mod config_errors;
pub mod config_loader;
pub mod settings;
mod utils;

pub use settings::WebSettings;

pub const JOB_TAG: &str = "web-extension";
pub use utils::html_escape;

pub mod branding {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct BrandingConfig {
        #[serde(default)]
        pub name: String,
        #[serde(default)]
        pub domain: String,
        #[serde(default)]
        pub display_name: String,
        #[serde(default)]
        pub title: String,
        #[serde(default)]
        pub description: String,
        #[serde(default)]
        pub tagline: String,
        #[serde(default)]
        pub copyright: String,
        #[serde(default, alias = "themeColor")]
        pub theme_color: String,
        #[serde(default)]
        pub platform_name: String,
        #[serde(default)]
        pub support_email: String,
        #[serde(default)]
        pub logo_light: String,
        #[serde(default)]
        pub logo_dark: String,
        #[serde(default)]
        pub favicon: String,
        #[serde(default)]
        pub twitter_handle: String,
        #[serde(default)]
        pub image: String,
    }
}

pub use branding::BrandingConfig;
