use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::{Map, Value};
use systemprompt_device::accounts::{
    Accounts, AccountsConfig, Browser, BrowserError, FileAccountStore,
};
use systemprompt_device::client::HttpClient;
use systemprompt_device::protocol::ids::InstallId;
use systemprompt_engine::config::{Layout, Paths};
use systemprompt_harness::contract::{Dependencies, SpExtension, SpExtensions};
use systemprompt_harness::extension::{
    Enablement, ExtensionId, HostInfo, SettingsAccess, SpContext, SpPaths,
};
use systemprompt_harness::members::routines::RoutinesExtension;
use systemprompt_harness::members::routines::contract::RoutinesConfig;
use systemprompt_harness::members::routines::contract::farm::{FarmConfig, FarmRetryPolicy};
use systemprompt_identifiers::{HostId, McpServerId};
use tokio::sync::watch;
use url::Url;

fn http() -> HttpClient {
    HttpClient::new(
        "sp-routines-tests/0.0.0",
        systemprompt_identifiers::HostId::new("harness"),
    )
    .unwrap()
}

#[derive(Debug)]
struct NoBrowser;

impl Browser for NoBrowser {
    fn open(&self, _url: &Url) -> Result<(), BrowserError> {
        Ok(())
    }
}

struct MemorySettings {
    values: Mutex<std::collections::BTreeMap<ExtensionId, Map<String, Value>>>,
    changes: watch::Sender<u64>,
}

impl SettingsAccess for MemorySettings {
    fn read(&self, extension: &ExtensionId) -> Option<Map<String, Value>> {
        self.values.lock().unwrap().get(extension).cloned()
    }

    fn write(&self, extension: &ExtensionId, values: Map<String, Value>) {
        self.values
            .lock()
            .unwrap()
            .insert(extension.clone(), values);
        self.changes.send_modify(|count| *count += 1);
    }

    fn changes(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }
}

pub(crate) fn config() -> RoutinesConfig {
    RoutinesConfig {
        routines_path: "/api/fixture/routines/v1".to_owned(),
        chats_path: "/api/fixture/chats/v1".to_owned(),
        plans_dir: ".fixture/plans".into(),
        routine_context: "fixture_routine".to_owned(),
        plan_context: "fixture_plan".to_owned(),
        farm: FarmConfig {
            server: McpServerId::new("fixture-farm"),
            policy: FarmRetryPolicy::default(),
        },
    }
}

pub(crate) fn provide(extension: &Arc<RoutinesExtension>, ctx: &SpContext) -> Dependencies {
    let member: Arc<dyn SpExtension> = Arc::<RoutinesExtension>::clone(extension);
    SpExtensions::from_extensions([member])
        .unwrap()
        .assemble(ctx, Dependencies::new().with(config()))
        .unwrap()
}

pub(crate) fn context(root: &Path) -> SpContext {
    let accounts = Accounts::open(AccountsConfig {
        http: http(),
        sealer: Arc::new(systemprompt_device::secure::MemorySealer::for_tests()),
        store: Arc::new(FileAccountStore::new(root.join("accounts.json"))),
        product: "Harness Tests".to_owned(),
        install_id: InstallId::new("install-1"),
        browser: Arc::new(NoBrowser),
        device_name: "Harness Tests on WS-1".to_owned(),
    })
    .unwrap();
    SpContext {
        host: HostId::new("harness"),
        info: HostInfo {
            product: "Harness Tests",
            display_name: "Harness Tests",
            version: "0.0.0",
        },
        paths: SpPaths {
            engine: Paths {
                home: root.join("home"),
                data: root.join("data"),
                config: root.join("config"),
                cache: root.join("cache"),
                state: root.join("state"),
                tmp: root.join("tmp"),
            },
            layout: Layout::new(".harness", "harness.json"),
            state: root.join("state"),
            cache: root.join("cache"),
            documents: None::<PathBuf>,
        },
        accounts,
        http: http(),
        settings: Arc::new(MemorySettings {
            values: Mutex::new(std::collections::BTreeMap::new()),
            changes: watch::channel(0).0,
        }),
        enablement: Enablement::new(),
    }
}
