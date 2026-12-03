//! The host-owned boot state the web crates read: profile, resolved config,
//! services view, services root, secrets, token authority and subject
//! attribute source.
//!
//! Core hands these to an extension through `ExtensionContext`; a
//! [`HostContext`] captures them once at router or job construction and is
//! passed down to every handler and repository that reads them.

use std::path::Path;
use std::sync::Arc;

use systemprompt::extension::ExtensionContext;
use systemprompt::manifest::services::ServicesView;
use systemprompt::manifest::services::root::ActiveServicesRoot;
use systemprompt::manifest::{Config, Profile, ServicesConfig};
use systemprompt::models::auth::TokenAuthority;
use systemprompt::models::authz::SubjectAttributeSource;
use systemprompt::traits::SecretStore;

/// The boot state captured from the core extension context.
#[derive(Clone)]
pub struct HostContext {
    profile: Arc<Profile>,
    config: Arc<Config>,
    services: ServicesView,
    services_root: ActiveServicesRoot,
    secrets: Arc<dyn SecretStore>,
    tokens: Arc<dyn TokenAuthority>,
    subjects: Arc<dyn SubjectAttributeSource>,
}

impl std::fmt::Debug for HostContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HostContext")
            .field("services_root", &self.services_root.path)
            .finish_non_exhaustive()
    }
}

impl HostContext {
    #[must_use]
    pub fn from_extension(ctx: &dyn ExtensionContext) -> Self {
        Self {
            profile: ctx.profile(),
            config: ctx.app_config(),
            services: ctx.services(),
            services_root: ctx.services_root(),
            secrets: ctx.secrets(),
            tokens: ctx.token_authority(),
            subjects: ctx.subject_attributes(),
        }
    }

    #[must_use]
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    #[must_use]
    pub const fn profile_arc(&self) -> &Arc<Profile> {
        &self.profile
    }

    #[must_use]
    pub fn config(&self) -> &Config {
        &self.config
    }

    #[must_use]
    pub const fn config_arc(&self) -> &Arc<Config> {
        &self.config
    }

    #[must_use]
    pub const fn services_view(&self) -> &ServicesView {
        &self.services
    }

    #[must_use]
    pub fn services(&self) -> Arc<ServicesConfig> {
        self.services.config()
    }

    #[must_use]
    pub const fn services_root(&self) -> &ActiveServicesRoot {
        &self.services_root
    }

    #[must_use]
    pub fn services_dir(&self) -> &Path {
        &self.services_root.path
    }

    #[must_use]
    pub const fn secrets(&self) -> &Arc<dyn SecretStore> {
        &self.secrets
    }

    #[must_use]
    pub const fn tokens(&self) -> &Arc<dyn TokenAuthority> {
        &self.tokens
    }

    #[must_use]
    pub const fn subjects(&self) -> &Arc<dyn SubjectAttributeSource> {
        &self.subjects
    }
}
