//! The person's session is the host's alone: once the host has taken it,
//! nothing built from the extension context (the Drive's engine half and its
//! tools, any other extension's provided values) can take it or find it, and
//! without a held session the host gets no person client.

use std::sync::Arc;

use systemprompt_device::accounts::PersonSessions;
use systemprompt_device::client::PersonUiClient;
use systemprompt_harness::members::drive::{DriveExtension, DriveHandle};
use systemprompt_harness::person::{PersonAbsent, PersonSession};
use systemprompt_identifiers::ClientId;

use super::support::{context, http};
use crate::members::assembly::{assemble, member};

fn person_ui() -> PersonUiClient {
    PersonUiClient {
        client_id: ClientId::new("desktop-ui"),
        redirect_uri: "http://127.0.0.1/person-ui/callback".to_owned(),
        scope: "user".to_owned(),
    }
}

#[tokio::test]
async fn the_tool_path_cannot_obtain_the_person_session() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = context(dir.path(), None);
    let host = PersonSession::take(&ctx.accounts, http(), person_ui());
    assert!(host.is_some());

    let drive = Arc::new(DriveExtension::default());
    let assembled = assemble(&ctx, [member(&drive)]);
    let engine = assembled.engine(&DriveExtension::ID);
    assert!(!engine.tools().is_empty());
    assert!(assembled.is_provided::<DriveHandle>());

    assert!(!assembled.is_provided::<PersonSession>());
    assert!(!assembled.is_provided::<PersonSessions>());
    assert!(ctx.accounts.take_person_sessions(person_ui()).is_none());
    assert!(PersonSession::take(&ctx.accounts, http(), person_ui()).is_none());
    let cloned = Arc::new(ctx.clone());
    assert!(cloned.accounts.take_person_sessions(person_ui()).is_none());
}

#[tokio::test]
async fn without_a_held_session_the_host_gets_no_person_client() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = context(dir.path(), None);
    let host = PersonSession::take(&ctx.accounts, http(), person_ui()).unwrap();

    assert!(!host.is_held());
    assert!(matches!(host.client(), Err(PersonAbsent::NoActiveAccount)));
    assert!(matches!(host.drive(), Err(PersonAbsent::NoActiveAccount)));
}
