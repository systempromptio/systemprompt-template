//! The live line: a phone's open session is listed with its turn, stopping
//! the share tells the phone and empties the list, the recent connections
//! are logged and bounded, and a changed desktop key stays flagged across
//! restarts until acknowledged.

use std::sync::Arc;

use serde_json::json;
use systemprompt::device::secure::MemorySealer;
use systemprompt::remote_protocol::keys::KeyPair;
use systemprompt::traits::CancellationToken;
use systemprompt_device_members::remote::history::RECENT_LENGTH;
use systemprompt_device_members::remote::ledger::PhoneLedger;
use systemprompt_device_members::remote::{
    DeskConnection, DeskConnectionEnd, DeskTurn, RemoteDeskHandle, RemoteDeskHost,
};

use super::support::{Desk, engine, protocol};
use super::tunnel_tests::{ask, paired_phone};

#[tokio::test]
async fn an_opened_session_is_driven_until_the_desktop_stops_sharing_it() {
    let desk = Desk::start().await;
    let key = KeyPair::generate().unwrap();
    let mut phone = paired_phone(&desk, &key).await;
    let events = phone.fetch("GET", "/v1/events", None).await;
    let session = desk.session.id.as_str().to_owned();
    assert_eq!(
        ask(&mut phone, json!({"op": "open", "session_id": session})).await,
        json!({"outcome": "done"})
    );
    desk.until(|desk| desk.handle.view().driving.len() == 1)
        .await;
    let driving = desk.handle.view().driving;
    assert_eq!(driving[0].session_id, desk.session.id);
    assert_eq!(driving[0].phone, key.public.peer_id());
    assert_eq!(driving[0].phone_name, key.public.fingerprint());
    assert_eq!(driving[0].turn, DeskTurn::Idle);
    assert!(driving[0].since > 0);

    assert_eq!(desk.handle.stop_sharing(&desk.session.id), 1);
    phone
        .until(|phone| {
            phone
                .stream(events)
                .lines()
                .iter()
                .any(|line| line["type"] == "session_removed")
        })
        .await;
    let lines = phone.stream(events).lines();
    let stopped = lines
        .iter()
        .find(|line| line["type"] == "sharing_stopped")
        .unwrap();
    assert_eq!(stopped["session_id"], session.as_str());
    assert_eq!(stopped["reason"], "stopped_on_desktop");
    assert!(desk.handle.view().driving.is_empty());
    assert_eq!(
        ask(&mut phone, json!({"op": "open", "session_id": session})).await,
        json!({"outcome": "refused", "reason": "not_allowed"})
    );
    assert_eq!(desk.handle.stop_sharing_all(), 0);

    desk.handle.revoke(&key.public.peer_id()).await.unwrap();
    let recent = desk.handle.view().recent;
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].phone, key.public.peer_id());
    assert_eq!(recent[0].ended, DeskConnectionEnd::Revoked);
    assert!(recent[0].ended_at >= recent[0].started_at);
}

#[test]
fn the_recent_connections_are_newest_first_and_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = PhoneLedger::open(dir.path()).unwrap();
    let phone = KeyPair::generate().unwrap().public.peer_id();
    for at in 0..30 {
        ledger
            .record_connection(DeskConnection {
                phone,
                name: format!("Pixel {at}"),
                started_at: at,
                ended_at: at + 1,
                ended: DeskConnectionEnd::Expired,
            })
            .unwrap();
    }
    let recent = PhoneLedger::open(dir.path()).unwrap().recent();
    assert_eq!(recent.len(), RECENT_LENGTH);
    assert_eq!(recent[0].name, "Pixel 29");
    assert!(
        recent
            .windows(2)
            .all(|pair| pair[0].ended_at >= pair[1].ended_at)
    );
}

fn restarted(dir: &std::path::Path, sealer: &Arc<MemorySealer>) -> RemoteDeskHandle {
    let cancel = CancellationToken::new();
    let handle = RemoteDeskHandle::default();
    let state = dir.join("remote");
    handle.attach_state(&state).unwrap();
    handle
        .attach_host(
            &state,
            RemoteDeskHost {
                engine: engine(dir, &cancel),
                sealer: Arc::<MemorySealer>::clone(sealer),
                name: "Studio".to_owned(),
                protocol: protocol(),
            },
        )
        .unwrap();
    handle
}

#[tokio::test]
async fn a_changed_desktop_key_is_flagged_across_restarts_until_acknowledged() {
    let dir = tempfile::tempdir().unwrap();
    let sealer = Arc::new(MemorySealer::for_tests());
    let first = restarted(dir.path(), &sealer);
    assert!(first.view().key_changed.is_none());
    let before = first.view().fingerprint.unwrap();
    assert!(restarted(dir.path(), &sealer).view().key_changed.is_none());

    std::fs::remove_file(dir.path().join("remote").join("desk.key")).unwrap();
    let changed = restarted(dir.path(), &sealer).view().key_changed.unwrap();
    assert_eq!(changed.previous, before);
    assert_ne!(changed.current, before);

    let again = restarted(dir.path(), &sealer);
    assert_eq!(again.view().key_changed, Some(changed));
    assert!(again.acknowledge_key_change().unwrap());
    assert!(restarted(dir.path(), &sealer).view().key_changed.is_none());
}
