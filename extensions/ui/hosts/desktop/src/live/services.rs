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
    Accounts, AccountsConfig, AccountsError, Browser, BrowserError, FileAccountStore, computer_name,
};
use systemprompt_device::client::{HttpClient, HttpClientError};
use systemprompt_device_members::brain::{BRAIN_EXTENSION, BrainExtension, BrainService};
use systemprompt_device_members::drive::{DriveExtension, DriveHandle};
use systemprompt_device_members::notifications::{NotificationsExtension, NotificationsHandle};
use systemprompt_device_members::remote::{RemoteDeskExtension, RemoteDeskHandle};
use systemprompt_device_members::routines::config::RoutinesConfig;
use systemprompt_device_members::routines::{RoutinesExtension, RoutinesHandle};
use systemprompt_device_members::work::{WorkBindings, WorkExtension};
use systemprompt_engine::config::Layout;
use systemprompt_engine::llm::{HttpTransport, TransportError};
use systemprompt_engine::mcp::ClientInfo;
use systemprompt_engine::run::extension::ExtensionSet;
use systemprompt_engine::run::{Engine, EngineError, EngineOptions, Governor};
use systemprompt_engine::store::{Store, StoreError};
use systemprompt_harness::contract::{
    Dependencies, DeviceSlotError, EngineExtensions, SpExtensionRegistration, SpExtensions,
};
use systemprompt_harness::extension::{
    Enablement, ExtensionError, ExtensionSettings, HostInfo, ManifestAppliers, SettingsAccess,
    SpContext, SpPaths,
};
use systemprompt_harness::governance::{Governance, GovernanceExtension};
use systemprompt_harness::projection::Applier;
use systemprompt_harness::sync::{SyncDeps, SyncEngine, SyncError};
use systemprompt_harness_brand::Identity;
use systemprompt_identifiers::InstallId;
use systemprompt_traits::{BackgroundTasks, CancellationToken};
use url::Url;

use super::extension_prefs::ExtensionPrefs;
use super::extension_services;
use super::held::Held;
use super::members::{MembersExtension, MembersHandle};
use super::paths::LivePaths;
use super::person::PersonDrive;
use super::product::{self, HOST};
use super::publishing_run::DevicePublishing;

// Why: only the extensions this window wires end to end (N13); a headless
// command links the same set, so a run offers the tools the window does.
pub(crate) const WIRED: [SpExtensionRegistration; 8] = [
    SpExtensionRegistration::core::<GovernanceExtension>(GovernanceExtension::ID),
    SpExtensionRegistration::core::<NotificationsExtension>(NotificationsExtension::ID),
    SpExtensionRegistration::core::<BrainExtension>(BRAIN_EXTENSION),
    SpExtensionRegistration::core::<DriveExtension>(DriveExtension::ID),
    SpExtensionRegistration::core::<WorkExtension>(WorkExtension::ID),
    SpExtensionRegistration::core::<RoutinesExtension>(RoutinesExtension::ID),
    SpExtensionRegistration::core::<RemoteDeskExtension>(RemoteDeskExtension::ID),
    SpExtensionRegistration::of::<MembersExtension>(MembersExtension::ID),
];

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
    Store(#[source] StoreError),
    #[error("the instance HTTP client could not be built: {0}")]
    Http(#[source] HttpClientError),
    #[error("the saved accounts could not be opened: {0}")]
    Accounts(#[source] AccountsError),
    #[error("the model HTTP client could not be built: {0}")]
    Transport(#[source] TransportError),
    #[error("the linked extensions could not be resolved: {0}")]
    Extensions(#[source] ExtensionError),
    #[error("the linked extensions' contributions could not be assembled: {0}")]
    Assembly(#[source] DeviceSlotError),
    #[error("the linked extensions could not be assembled: the {0} extension shared nothing")]
    Unshared(&'static str),
    #[error("the engine could not be started: {0}")]
    Engine(#[source] EngineError),
    #[error("the live sync could not be started: {0}")]
    Sync(#[source] SyncError),
}

systemprompt_ui_views::components::opaque_debug!(Services);

pub struct Services {
    pub paths: LivePaths,
    pub http: HttpClient,
    pub enablement: Enablement,
    pub store: Store,
    pub engine: Engine,
    pub accounts: Accounts,
    pub person: PersonDrive,
    pub sync: SyncEngine,
    pub notifications: NotificationsHandle,
    pub brain: BrainService,
    pub drive: DriveHandle,
    // Why: the messaging member's routes the Messages destination calls.
    pub members: MembersHandle,
    // Why: the routines store, the clock's due runs and the farm client.
    pub routines: RoutinesHandle,
    // Why: what each session is bound to in the working pane.
    pub work: WorkBindings,
    // Why: remote control from paired phones, the Remote control page's.
    pub remote: RemoteDeskHandle,
    pub drive_settings: ExtensionSettings,
    pub layout: Layout,
    pub governance: Arc<Governance>,
    pub publishing: DevicePublishing,
    pub(super) held: Held,
    tasks: BackgroundTasks,
    cancel: CancellationToken,
}

fn shared<T: Clone + Send + Sync + 'static>(
    resolved: &Dependencies,
    name: &'static str,
) -> Result<T, StartError> {
    resolved
        .get::<T>()
        .map(T::clone)
        .map_err(|_missing| StartError::Unshared(name))
}

fn engine_extensions(resolved: &Dependencies) -> Result<ExtensionSet, StartError> {
    resolved
        .find::<Arc<EngineExtensions>>()
        .map_or_else(
            || Ok(ExtensionSet::default()),
            |extensions| extensions.resolve(),
        )
        .map_err(|source| StartError::Extensions(ExtensionError::Resolve(source)))
}

fn appliers(resolved: &Dependencies, enablement: &Enablement) -> Arc<ManifestAppliers> {
    resolved.find::<Arc<ManifestAppliers>>().map_or_else(
        || Arc::new(ManifestAppliers::new(Vec::new(), enablement.clone())),
        Arc::clone,
    )
}

impl Services {
    // Why: must run inside the runtime, where the engine, accounts and sync spawn.
    #[expect(
        clippy::too_many_lines,
        reason = "one element tree or match, read top to bottom"
    )]
    pub fn start(identity: &'static Identity, paths: LivePaths) -> Result<Self, StartError> {
        paths.ensure().map_err(|source| StartError::Directories {
            path: paths.root.display().to_string(),
            source,
        })?;
        let layout = product::layout(identity);
        let store = Store::open(paths.store_file()).map_err(StartError::Store)?;
        let user_agent = format!("{HOST}/{}", identity.version());
        let host = product::host();
        let http = HttpClient::new(&user_agent, host.clone()).map_err(StartError::Http)?;
        let accounts = Accounts::open(AccountsConfig {
            http: http.clone(),
            sealer: systemprompt_device::secure::platform_sealer(identity.app_id()),
            store: Arc::new(FileAccountStore::new(paths.accounts_file())),
            product: identity.product().to_owned(),
            install_id: InstallId::new(uuid::Uuid::new_v4().to_string()),
            browser: Arc::new(SystemBrowser),
            device_name: identity.device_label(&computer_name()),
        })
        .map_err(StartError::Accounts)?;
        let person = PersonDrive::take(&accounts, http.clone());
        let cancel = CancellationToken::new();
        let governance = Governance::new(&cancel, host.clone());
        let governor: Arc<dyn Governor> = Arc::<Governance>::clone(&governance);
        let settings: Arc<dyn SettingsAccess> = Arc::new(ExtensionPrefs::open(&paths.state));
        let context = SpContext {
            host,
            info: HostInfo {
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
            enablement: Enablement::new(),
        };
        let extensions =
            SpExtensions::from_registrations(&WIRED).map_err(StartError::Extensions)?;
        // Why: governance and the session store are seeded before the members
        // contribute, so governance's halves and the work bindings find them;
        // the routines member requires its routes and keys of this product.
        let seed = Dependencies::new()
            .with(Arc::clone(&governance))
            .with(store.clone())
            .with(RoutinesConfig::dynwork());
        let mut resolved = extensions
            .assemble(&context, seed)
            .map_err(StartError::Assembly)?;
        let notifications: NotificationsHandle = shared(&resolved, "notifications")?;
        let brain: BrainService = shared(&resolved, "brain")?;
        let drive: DriveHandle = shared(&resolved, "Drive")?;
        let members: MembersHandle = shared(&resolved, "site members")?;
        let work: WorkBindings = shared(&resolved, "work")?;
        let routines: RoutinesHandle = shared(&resolved, "routines")?;
        let remote: RemoteDeskHandle = shared(&resolved, "remote control")?;
        let drive_settings = context.settings_for(&DriveExtension::ID);
        let transport = HttpTransport::new().map_err(StartError::Transport)?;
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
            extensions: engine_extensions(&resolved)?,
            lsp_client_name: Some(HOST.to_owned()),
        })
        .map_err(StartError::Engine)?;
        // Why: the routines runner begins each due local run's session on
        // this engine, as the person's own prompt would be.
        routines.attach_engine(Arc::new(engine.clone()));
        // Why: paired phones drive this engine.
        super::remote::attach(&remote, &context, &engine, identity);
        // Why: the sync hands each applied instance to every wired
        // extension's appliers; the enablement they publish is the
        // manifest's extension list, which the sidebar's destinations and
        // the extensions' services follow.
        let sync = SyncEngine::start(SyncDeps {
            accounts: accounts.clone(),
            governance: Arc::clone(&governance),
            appliers: appliers(&resolved, &context.enablement),
            applier: Applier::new(paths.engine(), layout.clone()),
            state_dir: paths.state.clone(),
            cache_dir: paths.cache.clone(),
            release_version: identity.version().to_owned(),
            cancel: cancel.child_token(),
        })
        .map_err(StartError::Sync)?;
        resolved.insert(sync.clone());
        let tasks = BackgroundTasks::new();
        extension_services::spawn_all(&tasks, &extensions, &resolved, &context);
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
            person,
            sync,
            notifications,
            brain,
            drive,
            members,
            routines,
            work,
            remote,
            drive_settings,
            layout,
            governance,
            publishing,
            held: Held::default(),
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
