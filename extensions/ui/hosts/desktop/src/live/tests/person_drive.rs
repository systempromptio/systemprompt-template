//! The person's UI session is the host's alone: the host takes it once when
//! the accounts open, so nothing built from the same accounts afterwards (the
//! extension context, the engine's halves, the tools) can take it; with no
//! session held a person's act uses the agent client, a Drive the instance
//! withholds stays withheld.

use std::sync::Arc;

use systemprompt_device::accounts::{Accounts, AccountsConfig, Browser, BrowserError};
use systemprompt_device::client::HttpClient;
use systemprompt_device::protocol::ids::InstallId;
use systemprompt_device::secure::MemorySealer;
use systemprompt_harness::members::drive::{DriveHandle, DriveWithheld};
use url::Url;

use super::super::person::{PersonDrive, person_ui_client};

#[derive(Debug, Clone, Copy)]
struct NoBrowser;

impl Browser for NoBrowser {
    fn open(&self, _url: &Url) -> Result<(), BrowserError> {
        Ok(())
    }
}

fn accounts(dir: &std::path::Path) -> Accounts {
    let _installed = rustls::crypto::ring::default_provider().install_default();
    let http = HttpClient::new(
        "harness-test",
        systemprompt_identifiers::HostId::new("harness"),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    Accounts::open(AccountsConfig {
        http,
        sealer: Arc::new(MemorySealer::for_tests()),
        store: Arc::new(systemprompt_device::accounts::FileAccountStore::new(
            dir.join("accounts.json"),
        )),
        product: "harness".to_owned(),
        install_id: InstallId::new(uuid::Uuid::new_v4().to_string()),
        browser: Arc::new(NoBrowser),
        device_name: "test".to_owned(),
    })
    .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_host_takes_the_person_session_once_and_nothing_after_it_can() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    let _entered = runtime.enter();
    let dir = std::env::temp_dir().join(format!("person-drive-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let accounts = accounts(&dir);
    let http = HttpClient::new(
        "harness-test",
        systemprompt_identifiers::HostId::new("harness"),
    )
    .unwrap_or_else(|e| panic!("{e}"));

    let host = PersonDrive::take(&accounts, http.clone());
    assert!(!host.is_held(), "no account is signed in");
    assert!(host.changes().is_some());

    let shared = accounts;
    assert!(PersonDrive::take(&shared, http).changes().is_none());
    assert!(shared.take_person_sessions(person_ui_client()).is_none());
    let _removed = std::fs::remove_dir_all(&dir);
}

#[test]
fn without_a_session_a_withheld_drive_stays_withheld() {
    let person = PersonDrive::default();
    assert!(!person.is_held());
    assert!(person.changes().is_none());
    assert!(matches!(
        person.client(&DriveHandle::new()),
        Err(DriveWithheld)
    ));
}
