use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::{Map, Value};
use systemprompt::device::accounts::{
    Accounts, AccountsConfig, Browser, BrowserError, FileAccountStore,
};
use systemprompt::device::client::SpClient;
use systemprompt::device::protocol::ids::{AccountId, InstallId, InstanceKey};
use systemprompt::engine::config::{Layout, Paths};
use systemprompt::harness::extension::{
    AppliedInstance, EnabledExtensions, Enablement, ExtensionId, HostInfo, SettingsAccess,
    SpContext, SpPaths,
};
use systemprompt::harness::projection::{Applied, Counts, Gateway};
use systemprompt::identifiers::HostId;
use tokio::sync::watch;
use url::Url;

use super::{StaticJwt, http};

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

pub(crate) fn context(root: &Path) -> SpContext {
    let accounts = Accounts::open(AccountsConfig {
        http: http(),
        sealer: Arc::new(systemprompt::device::secure::MemorySealer::for_tests()),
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

pub(crate) fn enabled(ids: &[&str]) -> EnabledExtensions {
    ids.iter()
        .map(|id| ExtensionId::try_new(*id).unwrap())
        .collect()
}

pub(crate) fn applied(url: &str, extensions: Option<EnabledExtensions>) -> AppliedInstance {
    AppliedInstance {
        account: AccountId::new("account-1"),
        applied: Applied {
            instance_url: url.to_owned(),
            instance_key: InstanceKey::new("alpha"),
            gateway: Gateway::default(),
            mcp: Vec::new(),
            governance_plugin: None,
            skill_owners: std::collections::BTreeMap::new(),
            publications: Vec::new(),
            default_theme: None,
            counts: Counts::default(),
        },
        client: SpClient::new(url, http()).unwrap(),
        credentials: Arc::new(StaticJwt),
        organisation: None,
        extensions,
    }
}
