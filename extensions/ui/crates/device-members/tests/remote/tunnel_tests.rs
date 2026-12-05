//! A scripted phone pairs with the desktop through the in-memory relay,
//! follows its sessions, asks what it may and is refused the rest, resumes
//! its session on a new channel, and loses everything when revoked.

use serde_json::json;
use systemprompt::remote_protocol::keys::KeyPair;
use systemprompt::remote_protocol::pairing::Pairing;
use systemprompt::remote_protocol::phone::{PhoneReconnect, pair_phone, reconnect_phone};
use systemprompt::remote_protocol::session::{PairInput, SessionOptions};
use systemprompt::remote_wire::relay::{Presence, PresenceEvent};
use systemprompt_device_members::remote::ledger::DeskAuditEvent;

use super::support::{Desk, PhoneEnd, RELAY_TOKEN, now, protocol};

pub(super) async fn paired_phone(desk: &Desk, key: &KeyPair) -> PhoneEnd {
    let shown = desk.handle.pair().await.unwrap();
    assert!(desk.handle.view().pairing.is_some());
    let protocol = protocol();
    let pairing = Pairing::parse(&shown.qr, &protocol, now()).unwrap();
    assert_eq!(pairing.relay.as_deref(), Some(RELAY_TOKEN));
    let mut socket = desk.relay.phone_socket();
    let input = PairInput {
        protocol: &protocol,
        static_key: key,
        pairing: &pairing,
        now: now(),
        options: SessionOptions::default(),
        versions: None,
    };
    let (peer, channel) = pair_phone(&mut socket, input).await.unwrap();
    *desk.relay.phone.lock().unwrap() = Some(key.public.peer_id());
    PhoneEnd {
        socket,
        peer,
        channel,
        streams: std::collections::HashMap::new(),
    }
}

pub(super) async fn ask(phone: &mut PhoneEnd, op: serde_json::Value) -> serde_json::Value {
    let body = serde_json::to_vec(&op).unwrap();
    let stream = phone.fetch("POST", "/v1/remote", Some(&body)).await;
    phone.until(|phone| phone.finished(stream)).await;
    assert_eq!(phone.stream(stream).status, Some(200));
    phone.stream(stream).json()
}

async fn asks_only_what_it_may(phone: &mut PhoneEnd, session: &str) {
    assert_eq!(
        ask(phone, json!({"op": "open", "session_id": session})).await,
        json!({"outcome": "done"})
    );
    let unknown = json!({"op": "prompt", "session_id": "ses_0123456789abcdef", "text": "hi"});
    let refused = ask(phone, unknown).await;
    assert_eq!(refused["outcome"], "refused");
    assert_eq!(
        ask(phone, json!({"op": "stop", "session_id": session})).await,
        json!({"outcome": "refused", "reason": "already_settled"})
    );
    assert_eq!(
        ask(phone, json!({"op": "run_shell", "command": "ls"})).await,
        json!({"outcome": "refused", "reason": "unknown_request"})
    );

    let page = phone
        .fetch(
            "GET",
            &format!("/v1/sessions/{session}/messages?limit=5"),
            None,
        )
        .await;
    phone.until(|phone| phone.finished(page)).await;
    assert_eq!(phone.stream(page).status, Some(200));
    assert_eq!(phone.stream(page).json()["more"], false);

    let terminal = phone.fetch("GET", "/api/pty", None).await;
    phone.until(|phone| phone.finished(terminal)).await;
    assert_eq!(phone.stream(terminal).status, Some(403));
}

#[tokio::test]
async fn a_paired_phone_follows_the_desktop_and_asks_only_what_it_may() {
    let desk = Desk::start().await;
    let key = KeyPair::generate().unwrap();
    let mut phone = paired_phone(&desk, &key).await;
    desk.until(|desk| desk.handle.view().phones.len() == 1)
        .await;
    let view = desk.handle.view();
    assert!(view.pairing.is_none(), "a used pairing is hidden");
    assert_eq!(view.phones[0].id, key.public.peer_id());
    assert_eq!(view.audit[0].event, DeskAuditEvent::Paired);

    let events = phone.fetch("GET", "/v1/events", None).await;
    let session = desk.session.id.as_str().to_owned();
    phone
        .until(|phone| {
            phone.streams.get(&events).is_some_and(|heard| {
                heard
                    .lines()
                    .iter()
                    .any(|line| line["type"] == "session_updated")
            })
        })
        .await;
    let lines = phone.stream(events).lines();
    assert_eq!(lines[0], json!({"type": "reset"}));
    assert_eq!(lines[1], json!({"type": "desktop_named", "name": "Studio"}));
    assert_eq!(lines[2]["session"]["id"], session.as_str());

    asks_only_what_it_may(&mut phone, &session).await;

    desk.engine
        .store()
        .set_title(&desk.session.id, "Release notes, final")
        .unwrap();
    phone
        .until(|phone| {
            phone
                .stream(events)
                .lines()
                .iter()
                .any(|line| line["session"]["title"] == "Release notes, final")
        })
        .await;

    let presence = Presence {
        to: desk.handle.peer_id().unwrap(),
        phone: key.public.peer_id(),
        event: PresenceEvent::Connected,
    };
    desk.relay.tell_desktop(presence.encode()).await;
    desk.until(|desk| {
        desk.handle
            .view()
            .phones
            .first()
            .is_some_and(|phone| phone.online)
    })
    .await;

    assert!(
        desk.handle
            .rename(&key.public.peer_id(), "Kitchen tablet")
            .unwrap()
    );
    assert_eq!(desk.handle.view().phones[0].name, "Kitchen tablet");

    desk.handle.revoke(&key.public.peer_id()).await.unwrap();
    phone.until(|phone| phone.peer.closed().is_some()).await;
    assert_eq!(desk.handle.view().phones.len(), 0);
    assert_eq!(desk.relay.revoked.lock().unwrap().as_slice(), ["device-7"]);
    assert_eq!(desk.handle.view().audit[0].event, DeskAuditEvent::Revoked);
}

#[tokio::test]
async fn a_phone_resumes_its_session_and_an_unpaired_phone_is_refused() {
    let desk = Desk::start().await;
    let key = KeyPair::generate().unwrap();
    let paired = paired_phone(&desk, &key).await;
    let PhoneEnd { socket, peer, .. } = paired;
    let mut socket = socket;
    let mut held = Some(peer);
    let protocol = protocol();
    let request = PhoneReconnect {
        protocol: &protocol,
        static_key: &key,
        desktop_key: Pairing::parse(&desk.handle.pair().await.unwrap().qr, &protocol, now())
            .unwrap()
            .desktop_key,
        versions: None,
        options: SessionOptions::default(),
        now: now(),
    };
    let channel = reconnect_phone(&mut socket, request.clone(), &mut held)
        .await
        .unwrap();
    let mut phone = PhoneEnd {
        socket,
        peer: held.take().unwrap(),
        channel,
        streams: std::collections::HashMap::new(),
    };
    assert_eq!(
        ask(&mut phone, json!({"op": "sync"})).await,
        json!({"outcome": "done"})
    );
    assert_eq!(desk.handle.view().phones.len(), 1);

    let stranger = KeyPair::generate().unwrap();
    desk.relay.give_back(phone.socket);
    let mut other = desk.relay.phone_socket();
    let refused = reconnect_phone(
        &mut other,
        PhoneReconnect {
            static_key: &stranger,
            ..request
        },
        &mut None,
    )
    .await;
    assert!(refused.is_err());
    assert_eq!(desk.handle.view().phones.len(), 1);
}
