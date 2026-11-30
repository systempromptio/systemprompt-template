//! The systemprompt side of the live app, built once inside the tokio
//! runtime: the session store, the accounts (the sign-in and its sealed
//! credential), governance installed as the engine's governor, the engine,
//! and the live sync that keeps governance current from the signed-in
//! instance. Shutdown runs in the reverse order of dependence.

use std::sync::Arc;
use std::time::Duration;

use systemprompt_device::accounts::{Accounts, AccountsConfig, Browser, BrowserError, computer_name};
use systemprompt_device::client::HttpClient;
use systemprompt_device::protocol::ids::InstallId;
use systemprompt_engine::config::Layout;
use systemprompt_engine::llm::HttpTransport;
use systemprompt_engine::mcp::ClientInfo;
use systemprompt_engine::run::extension::ExtensionSet;
use systemprompt_engine::run::{Engine, EngineOptions, Governor};
use systemprompt_engine::store::Store;
use systemprompt_harness::extension::{
    Enablement, ManifestApplier, ManifestAppliers, Resolved, SpExtension as _,
};
use systemprompt_harness::governance::{Governance, GovernanceApplier, GovernanceExtension};
use systemprompt_harness::projection::Applier;
use systemprompt_harness::sync::{SyncDeps, SyncEngine};
use systemprompt_harness_brand::Identity;
use systemprompt_traits::CancellationToken;
use url::Url;

use super::paths::LivePaths;

// Why: the name the engine and the instance know this host by; core's
// HostKind::Harness, which this crate does not link.
const HOST: &str = "harness";
const SHUTDOWN_WAIT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, Default)]
struct SystemBrowser;

impl Browser for SystemBrowser {
    fn open(&self, url: &Url) -> Result<(), BrowserError> {
        open::that_detached(url.as_str()).map_err(BrowserError)
    }
}

/// Why startup stopped, named for the person reading the terminal.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("the data directory {path} could not be created: {source}")]
    Directories {
        path: String,
        source: std::io::Error,
    },
    #[error("the session store could not be opened: {0}")]
    Store(String),
    #[error("the instance HTTP client could not be built: {0}")]
    Http(String),
    #[error("the saved accounts could not be opened: {0}")]
    Accounts(String),
    #[error("the model HTTP client could not be built: {0}")]
    Transport(String),
    #[error("the engine could not be started: {0}")]
    Engine(String),
    #[error("the live sync could not be started: {0}")]
    Sync(String),
}

pub struct Services {
    pub paths: LivePaths,
    pub http: HttpClient,
    pub enablement: Enablement,
    pub store: Store,
    pub engine: Engine,
    pub accounts: Accounts,
    pub sync: SyncEngine,
    governance: Arc<Governance>,
    cancel: CancellationToken,
}

impl Services {
    // Why: must run inside the runtime (the engine, accounts and sync spawn
    // their tasks on it).
    pub fn start(identity: &'static Identity, paths: LivePaths) -> Result<Self, StartError> {
        paths.ensure().map_err(|source| StartError::Directories {
            path: paths.root.display().to_string(),
            source,
        })?;
        let layout = Layout {
            project_dir: identity.config_dir_name().to_owned(),
            ..Layout::default()
        };
        let store = Store::open(paths.store_file()).map_err(|e| StartError::Store(e.to_string()))?;
        let user_agent = format!("{HOST}/{}", identity.version());
        let http = HttpClient::new(&user_agent).map_err(|e| StartError::Http(e.to_string()))?;
        let accounts = Accounts::open(AccountsConfig {
            http: http.clone(),
            sealer: systemprompt_device::secure::platform_sealer(identity.app_id()),
            state_file: paths.accounts_file(),
            product: identity.product().to_owned(),
            install_id: InstallId::new(uuid::Uuid::new_v4().to_string()),
            browser: Arc::new(SystemBrowser),
            device_name: identity.device_label(&computer_name()),
        })
        .map_err(|e| StartError::Accounts(e.to_string()))?;
        let cancel = CancellationToken::new();
        let governance = Governance::new(&cancel);
        let governor: Arc<dyn Governor> = Arc::<Governance>::clone(&governance);
        let transport = HttpTransport::new().map_err(|e| StartError::Transport(e.to_string()))?;
        let mut client_info = ClientInfo::new(HOST, identity.version());
        client_info.title = Some(identity.display_name().to_owned());
        let engine = Engine::new(EngineOptions {
            paths: paths.engine(),
            layout: layout.clone(),
            store: store.clone(),
            governor,
            transport: Arc::new(transport),
            client_info,
            search_path: std::env::var_os("PATH"),
            path_ext: std::env::var_os("PATHEXT"),
            extensions: ExtensionSet::default(),
            lsp_client_name: Some(HOST.to_owned()),
        })
        .map_err(|e| StartError::Engine(e.to_string()))?;
        // Why: the sync hands each applied instance to governance through
        // this applier; without it the engine has no models, no servers and
        // no one to authorise a call. No other instance-side extension is
        // linked into this host yet. The enablement the sync publishes is the
        // manifest's extension list, which the sidebar's destinations follow.
        let governed: Arc<dyn ManifestApplier> =
            Arc::new(GovernanceApplier::new(Arc::clone(&governance)));
        let enablement = Enablement::new();
        let sync = SyncEngine::start(SyncDeps {
            accounts: accounts.clone(),
            governance: Arc::clone(&governance),
            appliers: ManifestAppliers::new(
                vec![Resolved {
                    metadata: GovernanceExtension.metadata(),
                    value: vec![governed],
                }],
                enablement.clone(),
            ),
            applier: Applier::new(paths.engine(), layout),
            state_dir: paths.state.clone(),
            cache_dir: paths.cache.clone(),
            release_version: identity.version().to_owned(),
            cancel: cancel.child_token(),
        })
        .map_err(|e| StartError::Sync(e.to_string()))?;
        Ok(Self {
            paths,
            http,
            enablement,
            store,
            engine,
            accounts,
            sync,
            governance,
            cancel,
        })
    }

    pub async fn shutdown(&self) {
        let stop = async {
            self.sync.shutdown().await;
            self.governance.clear();
            self.engine.shutdown().await;
            self.accounts.shutdown();
        };
        // Why: discard-ok: a shutdown that outlives the wait is abandoned with
        // the process; the store commits every write as it happens.
        drop(tokio::time::timeout(SHUTDOWN_WAIT, stop).await);
        self.cancel.cancel();
    }
}
