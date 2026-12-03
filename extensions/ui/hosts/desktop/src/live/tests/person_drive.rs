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
use systemprompt_identifiers::{DocumentFolderId, DocumentId, UserId};
use url::Url;

use super::super::drive::actions::{DriveRequest, OpTicket};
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
    let http = HttpClient::new("harness-test").unwrap_or_else(|e| panic!("{e}"));
    Accounts::open(AccountsConfig {
        http,
        sealer: Arc::new(MemorySealer::for_tests()),
        state_file: dir.join("accounts.json"),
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
    let http = HttpClient::new("harness-test").unwrap_or_else(|e| panic!("{e}"));

    let host = PersonDrive::take(&accounts, http.clone());
    assert!(!host.is_held(), "no account is signed in");
    assert!(host.changes().is_some());

    let shared = accounts.clone();
    assert!(PersonDrive::take(&shared, http).changes().is_none());
    assert!(shared.take_person_sessions(person_ui_client()).is_none());
    let _ = std::fs::remove_dir_all(&dir);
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

#[test]
fn the_persons_acts_are_the_ones_the_instance_answers_only_for_a_person() {
    let doc = DocumentId::new("5e6f7a8b-0000-4000-8000-000000000001");
    let folder = DocumentFolderId::new("5e6f7a8b-0000-4000-8000-000000000002");
    let person = [
        DriveRequest::Rename {
            ticket: OpTicket::default(),
            id: doc.clone(),
            name: "Plans".to_owned(),
        },
        DriveRequest::Move {
            ticket: OpTicket::default(),
            id: doc.clone(),
            to: Some(folder.clone()),
        },
        DriveRequest::CreateFolder {
            name: "New".to_owned(),
            parent: None,
        },
        DriveRequest::Trash {
            ticket: OpTicket::default(),
            id: doc.clone(),
        },
        DriveRequest::Untrash(doc.clone()),
        DriveRequest::Share {
            id: doc.clone(),
            user: UserId::new("2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a"),
            level: "edit".to_owned(),
        },
        DriveRequest::Grants(doc.clone()),
    ];
    for request in &person {
        assert!(request.is_person_act(), "{request:?}");
    }
    let agent = [
        DriveRequest::Open(doc.clone()),
        DriveRequest::Subfolders(Some(folder)),
        DriveRequest::Comments(doc),
    ];
    for request in &agent {
        assert!(!request.is_person_act(), "{request:?}");
    }
}
