//! Bootstrap-time loading of the `services/web/` YAML tree.
//!
//! Lives beside the config types it deserialises, so adding a YAML-backed
//! page section is one edit in this crate. Each section is read from the
//! host's active services root when the extension builds its providers and
//! routers; a load failure is logged and served as "section absent", never a
//! crash. Nothing here runs on a request path.

use std::path::Path;
use std::sync::Arc;

mod adfs;

use adfs::load_adfs_config;

use systemprompt_web_shared::HostContext;
use thiserror::Error;

#[doc(hidden)]
pub mod skills;

pub(crate) use skills::load_skills_page_config;

use crate::homepage::HomepageConfig;
use crate::navigation::{BrandingConfig, NavigationConfig};
use crate::skills_page::SkillsPageConfig;

#[derive(Debug, Clone, Error)]
pub enum ConfigError {
    #[error("Failed to parse {config_name}: {message}")]
    Parse {
        config_name: String,
        message: String,
    },
}

fn load_navigation_config(
    services_dir: &Path,
) -> Result<Option<Arc<NavigationConfig>>, ConfigError> {
    let Some(nav_value) = load_config_section(services_dir, "navigation.yaml")? else {
        return Ok(None);
    };

    let nav_config: NavigationConfig =
        serde_yaml::from_value(nav_value).map_err(|e| ConfigError::Parse {
            config_name: "navigation.yaml".to_owned(),
            message: e.to_string(),
        })?;

    tracing::info!("Loaded navigation config from config/navigation.yaml");

    Ok(Some(Arc::new(nav_config)))
}

fn load_homepage_config(
    services_dir: &Path,
) -> Result<Option<Arc<HomepageConfig>>, ConfigError> {
    let Some(homepage_value) = load_config_section(services_dir, "homepage.yaml")? else {
        return Ok(None);
    };

    let homepage_config: HomepageConfig =
        serde_yaml::from_value(homepage_value).map_err(|e| ConfigError::Parse {
            config_name: "homepage.yaml".to_owned(),
            message: e.to_string(),
        })?;

    tracing::info!("Loaded homepage config from config/homepage.yaml");

    Ok(Some(Arc::new(homepage_config)))
}

fn load_branding_config(services_dir: &Path) -> Result<Option<BrandingConfig>, ConfigError> {
    let Some(theme_value) = load_config_section(services_dir, "theme.yaml")? else {
        return Ok(None);
    };

    let Some(branding_value) = theme_value.get("branding") else {
        return Ok(None);
    };

    let branding_config: BrandingConfig =
        serde_yaml::from_value(branding_value.clone()).map_err(|e| ConfigError::Parse {
            config_name: "theme.yaml (branding section)".to_owned(),
            message: e.to_string(),
        })?;

    tracing::info!("Loaded branding config from config/theme.yaml");

    Ok(Some(branding_config))
}

// Why: Both router builds and the HTTP contract suite need the engine
// configured the same way; the templates read `branding.*` under strict mode,
// so an engine built without it fails to render every page that has one.
#[must_use]
pub fn branding_config(host: &HostContext) -> Option<BrandingConfig> {
    log_and_discard_err(
        load_branding_config(host.services_dir()),
        "Branding config error",
    )
}

#[must_use]
pub fn navigation_config(host: &HostContext) -> Option<Arc<NavigationConfig>> {
    log_and_discard_err(
        load_navigation_config(host.services_dir()),
        "Navigation config error",
    )
}

#[must_use]
pub fn homepage_config(host: &HostContext) -> Option<Arc<HomepageConfig>> {
    log_and_discard_err(
        load_homepage_config(host.services_dir()),
        "Homepage config error",
    )
}

#[must_use]
pub fn skills_page_config(host: &HostContext) -> Option<Arc<SkillsPageConfig>> {
    log_and_discard_err(
        load_skills_page_config(host.services_dir()),
        "Skills page config error",
    )
}

#[must_use]
pub fn adfs_config(host: &HostContext) -> Option<Arc<systemprompt_web_admin::AdfsConfig>> {
    log_and_discard_err(load_adfs_config(host), "ADFS config error")
}

#[doc(hidden)]
pub fn log_and_discard_err<T>(loaded: Result<Option<T>, ConfigError>, msg: &str) -> Option<T> {
    match loaded {
        Ok(val) => val,
        Err(error) => {
            tracing::error!(
                error = %error,
                config = msg,
                "Config failed to load; its pages and sections will not render"
            );
            None
        },
    }
}

pub(super) fn load_config_section(
    services_dir: &Path,
    filename: &str,
) -> Result<Option<serde_yaml::Value>, ConfigError> {
    let config_path = services_dir.join(format!("web/config/{filename}"));

    let yaml_content = match std::fs::read_to_string(&config_path) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            tracing::debug!(
                path = %config_path.display(),
                "Config file does not exist"
            );
            return Ok(None);
        },
        Err(e) => {
            return Err(ConfigError::Parse {
                config_name: filename.to_owned(),
                message: format!("Failed to read file: {e}"),
            });
        },
    };

    serde_yaml::from_str(&yaml_content)
        .map(Some)
        .map_err(|e| ConfigError::Parse {
            config_name: filename.to_owned(),
            message: e.to_string(),
        })
}
