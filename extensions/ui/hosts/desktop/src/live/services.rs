//! The systemprompt side of the live app, built once inside the tokio runtime:
//!
//! the session store, the accounts (the sign-in and its sealed credential),
//! governance installed as the engine's governor, the instance-side extensions
//! this host wires (governance, notifications, the brain, the Drive and the
//! working pane's bindings) with their engine halves, the engine, the live sync
//! that hands every applied instance to the extensions, and the extensions'
//! services while the instance admits them.
//!
//! Shutdown runs in the reverse order of dependence.

use std::sync::Arc;
use std::time::Duration;

use systemprompt_device::accounts::{
    Accounts, AccountsConfig, Browser, BrowserError, computer_name,
};
use systemprompt_device::client::HttpClient;
use systemprompt_device::protocol::ids::InstallId;
use systemprompt_engine::config::Layout;
use systemprompt_engine::llm::HttpTransport;
use systemprompt_engine::mcp::ClientInfo;
use systemprompt_engine::run::{Engine, EngineOptions, Governor};
use systemprompt_engine::store::Store;
use systemprompt_harness::extension::{
    Enablement, ExtensionSettings, Handles, HostInfo, SettingsAccess, SpContext,
    SpExtensionRegistration, SpExtensions, SpPaths,
};
use systemprompt_harness::governance::{Governance, GovernanceExtension};
use systemprompt_harness::members::brain::{BRAIN_EXTENSION, BrainExtension, BrainService};
use systemprompt_harness::members::drive::{DriveExtension, DriveHandle};
use systemprompt_harness::members::notifications::{NotificationsExtension, NotificationsHandle};
use systemprompt_harness::members::work::{WorkBindings, WorkExtension};
use systemprompt_harness::projection::Applier;
use systemprompt_harness::sync::{SyncDeps, SyncEngine};
use systemprompt_harness_brand::Identity;
use systemprompt_traits::{BackgroundTasks, CancellationToken};
use url::Url;

use super::extension_prefs::ExtensionPrefs;
use super::extension_services;
use super::paths::LivePaths;
use super::publishing_run::DevicePublishing;

// Why: only the extensions this window wires end to end (N13); a headless
// command links the same set, so a run offers the tools the window does.
pub(crate) const WIRED: [SpExtensionRegistration; 5] = [
    SpExtensionRegistration::of::<GovernanceExtension>(GovernanceExtension::ID),
    SpExtensionRegistration::of::<NotificationsExtension>(NotificationsExtension::ID),
    SpExtensionRegistration::of::<BrainExtension>(BRAIN_EXTENSION),
    SpExtensionRegistration::of::<DriveExtension>(DriveExtension::ID),
    SpExtensionRegistration::of::<WorkExtension>(WorkExtension::ID),
];

// Why: the name the engine and the instance know this host by; core's
// HostKind::Harness, which this crate does not link.
const HOST: &str = "harness";
const SHUTDOWN_WAIT: Duration = Duration::from_secs(5);
const TASKS_DRAIN: Duration = Duration::from_secs(3);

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
    #[error("the linked extensions could not be assembled: {0}")]
    Extensions(String),
    #[error("the engine could not be started: {0}")]
    Engine(String),
    #[error("the live sync could not be started: {0}")]
    Sync(String),
}

#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct Services {
    pub paths: LivePaths,
    pub http: HttpClient,
    pub enablement: Enablement,
    pub store: Store,
    pub engine: Engine,
    pub accounts: Accounts,
    pub sync: SyncEngine,
    pub notifications: NotificationsHandle,
    pub brain: BrainService,
    pub drive: DriveHandle,
    // Why: what each session is bound to in the working pane.
    pub work: WorkBindings,
    pub drive_settings: ExtensionSettings,
    pub layout: Layout,
    pub governance: Arc<Governance>,
    pub publishing: DevicePublishing,
    tasks: BackgroundTasks,
    cancel: CancellationToken,
}

impl Services {
    // Why: must run inside the runtime (the engine, accounts and sync spawn
    // their tasks on it).
    #[expect(
        clippy::too_many_lines,
        reason = "one element tree or match, read top to bottom"
    )]
    pub fn start(identity: &'static Identity, paths: LivePaths) -> Result<Self, StartError> {
        paths.ensure().map_err(|source| StartError::Directories {
            path: paths.root.display().to_string(),
            source,
        })?;
        let layout = Layout {
            project_dir: identity.config_dir_name().to_owned(),
            ..Layout::default()
        };
        let store =
            Store::open(paths.store_file()).map_err(|e| StartError::Store(e.to_string()))?;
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
        // Why: governance is in the shared handles before the extensions
        // provide theirs, so its extension's halves find it there.
        let handles = Handles::default();
        handles.insert(Arc::clone(&governance));
        let settings: Arc<dyn SettingsAccess> = Arc::new(ExtensionPrefs::open(&paths.state));
        let context = SpContext {
            host: HostInfo {
                product: identity.product(),
                display_name: identity.display_name(),
                version: identity.version(),
            },
            paths: SpPaths {
                engine: paths.engine(),
                layout: layout.clone(),
                state: paths.state.clone(),
                cache: paths.cache.clone(),
                // Why: the Drive's sync falls back to a folder under
                // Documents; with none offered it runs only in a folder the
                // person chose for it, never on its own.
                documents: None,
            },
            accounts: accounts.clone(),
            http: http.clone(),
            settings,
            handles,
            enablement: Enablement::new(),
        };
        let extensions = SpExtensions::from_registrations(&WIRED)
            .map_err(|e| StartError::Extensions(e.to_string()))?;
        extensions.provide(&context);
        let notifications = context
            .handles
            .get::<NotificationsHandle>()
            .map(|handle| NotificationsHandle::clone(&handle))
            .ok_or_else(|| {
                StartError::Extensions("the notifications extension shared no handle".to_owned())
            })?;
        let brain = context
            .handles
            .get::<BrainService>()
            .map(|service| BrainService::clone(&service))
            .ok_or_else(|| {
                StartError::Extensions("the brain extension shared no service".to_owned())
            })?;
        let drive = context
            .handles
            .get::<DriveHandle>()
            .map(|handle| DriveHandle::clone(&handle))
            .ok_or_else(|| {
                StartError::Extensions("the Drive extension shared no handle".to_owned())
            })?;
        let work = context
            .handles
            .get::<WorkBindings>()
            .map(|bindings| WorkBindings::clone(&bindings))
            .ok_or_else(|| {
                StartError::Extensions("the work extension shared no bindings".to_owned())
            })?;
        let drive_settings = context.settings_for(&DriveExtension::ID);
        let engine_extensions = extensions
            .engine_set(&context)
            .map_err(|e| StartError::Extensions(e.to_string()))?;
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
            extensions: engine_extensions,
            lsp_client_name: Some(HOST.to_owned()),
        })
        .map_err(|e| StartError::Engine(e.to_string()))?;
        // Why: the sync hands each applied instance to every wired
        // extension's appliers; the enablement they publish is the
        // manifest's extension list, which the sidebar's destinations and
        // the extensions' services follow.
        let sync = SyncEngine::start(SyncDeps {
            accounts: accounts.clone(),
            governance: Arc::clone(&governance),
            appliers: extensions.appliers(&context),
            applier: Applier::new(paths.engine(), layout.clone()),
            state_dir: paths.state.clone(),
            cache_dir: paths.cache.clone(),
            release_version: identity.version().to_owned(),
            cancel: cancel.child_token(),
        })
        .map_err(|e| StartError::Sync(e.to_string()))?;
        context.handles.insert(Arc::new(sync.clone()));
        let tasks = BackgroundTasks::new();
        extension_services::spawn_all(&tasks, &extensions, &context);
        // Why: started here, read for admission when the window first sees
        // the accounts; a session is published only once it is attached.
        let publishing = DevicePublishing::new(
            engine.clone(),
            accounts.clone(),
            paths.device_sessions.clone(),
            cancel.child_token(),
            (paths.engine(), layout.clone()),
        );
        Ok(Self {
            paths,
            http,
            enablement: context.enablement,
            store,
            engine,
            accounts,
            sync,
            notifications,
            brain,
            drive,
            work,
            drive_settings,
            layout,
            governance,
            publishing,
            tasks,
            cancel,
        })
    }

    pub async fn shutdown(&self) {
        let stop = async {
            self.sync.shutdown().await;
            if !self.tasks.shutdown_or_abort(TASKS_DRAIN).await.is_drained() {
                tracing::warn!("extension services outlived shutdown");
            }
            self.governance.clear();
            self.engine.shutdown().await;
            self.accounts.shutdown();
        };
        // Why: a shutdown that outlives the wait is abandoned with the
        // process; the store commits every write as it happens.
        if tokio::time::timeout(SHUTDOWN_WAIT, stop).await.is_err() {
            tracing::warn!("the services outlived the shutdown wait and are abandoned");
        }
        self.cancel.cancel();
    }
}
