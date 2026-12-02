//! The deployment facts and member-bound handles the admin surface reads.
//!
//! [`AdminEnv`] is built once, in the web member's provide fn, from the install
//! views (`ConfigView`, `ProfileView`, `InstallServicesView`), the open request
//! authenticator, the subject source cell and the member's conferred cipher
//! and share-token signer. The routers carry it as an `Extension` and the jobs
//! resolve it from their context; nothing in the crate reads a process global.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use systemprompt::config::AppPaths;
use systemprompt::extension::artifact_ui::DynArtifactUiRenderer;
#[cfg(feature = "mcp")]
use systemprompt::extension::mcp::artifacts::DynToolResultIngest;
use systemprompt::governance::authz::SubjectSourceCell;
use systemprompt::manifest::ConfigView;
use systemprompt::manifest::profile::ProfileView;
use systemprompt::manifest::services::{InstallServicesView, ServicesConfig};
use systemprompt::models::auth::DynRequestAuthenticator;
#[cfg(feature = "mcp")]
use systemprompt::traits::GitSourceSync;
use systemprompt::traits::{
    BackgroundTasks, BrokerCallVerifier, DeclaredSecrets, MemberCipher, ShareTokenSigner,
};

/// What the admin crate needs of the runtime, resolved once.
#[derive(Clone)]
pub struct AdminEnv(Arc<Inner>);

struct Inner {
    config: Arc<ConfigView>,
    profile: Arc<ProfileView>,
    services: InstallServicesView,
    authenticator: DynRequestAuthenticator,
    subjects: SubjectSourceCell,
    cipher: Arc<dyn MemberCipher>,
    share_tokens: Arc<dyn ShareTokenSigner>,
    secrets: DeclaredSecrets,
    paths: Arc<AppPaths>,
    artifact_ui: Option<DynArtifactUiRenderer>,
    #[cfg(feature = "mcp")]
    git_sync: Arc<dyn GitSourceSync>,
    broker_calls: Arc<dyn BrokerCallVerifier>,
    tasks: BackgroundTasks,
    #[cfg(feature = "mcp")]
    tool_result_ingest: Option<DynToolResultIngest>,
}

pub struct AdminEnvParts {
    pub config: Arc<ConfigView>,
    pub profile: Arc<ProfileView>,
    pub services: InstallServicesView,
    pub authenticator: DynRequestAuthenticator,
    pub subjects: SubjectSourceCell,
    pub cipher: Arc<dyn MemberCipher>,
    pub share_tokens: Arc<dyn ShareTokenSigner>,
    pub secrets: DeclaredSecrets,
    pub paths: Arc<AppPaths>,
    pub artifact_ui: Option<DynArtifactUiRenderer>,
    #[cfg(feature = "mcp")]
    pub git_sync: Arc<dyn GitSourceSync>,
    pub broker_calls: Arc<dyn BrokerCallVerifier>,
    pub tasks: BackgroundTasks,
}

impl std::fmt::Debug for AdminEnvParts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdminEnvParts")
            .field("profile", &self.profile.name)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for AdminEnv {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdminEnv")
            .field("profile", &self.0.profile.name)
            .finish_non_exhaustive()
    }
}

impl Inner {
    fn from_parts(parts: AdminEnvParts) -> Self {
        Self {
            config: parts.config,
            profile: parts.profile,
            services: parts.services,
            authenticator: parts.authenticator,
            subjects: parts.subjects,
            cipher: parts.cipher,
            share_tokens: parts.share_tokens,
            secrets: parts.secrets,
            paths: parts.paths,
            artifact_ui: parts.artifact_ui,
            #[cfg(feature = "mcp")]
            git_sync: parts.git_sync,
            broker_calls: parts.broker_calls,
            tasks: parts.tasks,
            #[cfg(feature = "mcp")]
            tool_result_ingest: None,
        }
    }
}

impl AdminEnv {
    #[must_use]
    pub fn new(parts: AdminEnvParts) -> Self {
        Self(Arc::new(Inner::from_parts(parts)))
    }

    // Why: the artifact ingest is the MCP member's, provided only by a
    // composition that links it; the hook track records a reported tool
    // result through it, and without one records none.
    #[cfg(feature = "mcp")]
    #[must_use]
    pub fn with_tool_result_ingest(
        parts: AdminEnvParts,
        tool_result_ingest: Option<DynToolResultIngest>,
    ) -> Self {
        let mut inner = Inner::from_parts(parts);
        inner.tool_result_ingest = tool_result_ingest;
        Self(Arc::new(inner))
    }

    #[must_use]
    pub fn config(&self) -> &ConfigView {
        &self.0.config
    }

    #[must_use]
    pub fn profile(&self) -> &ProfileView {
        &self.0.profile
    }

    #[must_use]
    pub fn services_view(&self) -> &InstallServicesView {
        &self.0.services
    }

    #[must_use]
    pub fn services(&self) -> Arc<ServicesConfig> {
        self.0.services.config()
    }

    #[must_use]
    pub fn active_services_root(&self) -> PathBuf {
        self.0.services.root().to_path_buf()
    }

    #[must_use]
    pub fn baked_services_root(&self) -> PathBuf {
        PathBuf::from(&self.0.config.services_path)
    }

    #[must_use]
    pub fn system_path(&self) -> &Path {
        Path::new(&self.0.config.system_path)
    }

    #[must_use]
    pub fn authenticator(&self) -> &DynRequestAuthenticator {
        &self.0.authenticator
    }

    #[must_use]
    pub fn subjects(&self) -> &SubjectSourceCell {
        &self.0.subjects
    }

    #[must_use]
    pub fn cipher(&self) -> &dyn MemberCipher {
        self.0.cipher.as_ref()
    }

    #[must_use]
    pub fn share_tokens(&self) -> &dyn ShareTokenSigner {
        self.0.share_tokens.as_ref()
    }

    #[must_use]
    pub fn secrets(&self) -> &DeclaredSecrets {
        &self.0.secrets
    }

    #[must_use]
    pub fn paths(&self) -> &AppPaths {
        &self.0.paths
    }

    #[must_use]
    pub fn artifact_ui(&self) -> Option<&DynArtifactUiRenderer> {
        self.0.artifact_ui.as_ref()
    }

    #[cfg(feature = "mcp")]
    #[must_use]
    pub fn git_sync(&self) -> &dyn GitSourceSync {
        self.0.git_sync.as_ref()
    }

    #[must_use]
    pub fn broker_calls(&self) -> &dyn BrokerCallVerifier {
        self.0.broker_calls.as_ref()
    }

    #[must_use]
    pub fn tasks(&self) -> &BackgroundTasks {
        &self.0.tasks
    }

    #[cfg(feature = "mcp")]
    #[must_use]
    pub fn tool_result_ingest(&self) -> Option<&DynToolResultIngest> {
        self.0.tool_result_ingest.as_ref()
    }
}
