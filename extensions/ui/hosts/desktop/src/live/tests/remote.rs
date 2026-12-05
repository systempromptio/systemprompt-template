//! The Remote control page joined to core's remote member: turning on asks
//! first, a pairing code counts down and is made again, a paired phone
//! shows its presence, rename and revoke go to the handle, the relay's
//! states are named, and the live line opens and stops a shared session.

use serde_json::{Value, json};
use systemprompt_device_members::remote::RemoteDeskView;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::remote::{
    LiveShare, PairingPanel, RelayState, RemoteIntent, RemoteNotOffered, RevokeAsk,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::remote::{self, RemoteEffect, RemoteEvent, page_model};
use super::super::{Effect, LiveApp, Page};
use super::{session, signed_in};

pub(super) const PHONE: &str = "0123456789abcdef0123456789abcdef";
const OTHER: &str = "fedcba9876543210fedcba9876543210";

pub(super) fn phone(id: &str, name: &str, online: bool) -> Value {
    json!({"id": id, "name": name, "fingerprint": "ab:cd", "paired_at": 0, "online": online})
}

pub(super) fn desk(over: &Value) -> RemoteDeskView {
    let mut base = json!({
        "enabled": true, "confirmed": true, "status": "connected", "failure": null,
        "instance": "https://acme.example", "fingerprint": "11:22", "pairing": null,
        "phones": [], "audit": []
    });
    if let (Some(base), Some(over)) = (base.as_object_mut(), over.as_object()) {
        base.extend(over.clone());
    }
    serde_json::from_value(base).unwrap_or_else(|e| panic!("{e}"))
}

fn heard(app: &mut LiveApp, over: &Value) {
    remote::on_event(app, RemoteEvent::View(Box::new(desk(over))));
}

fn remote_effects(app: &mut LiveApp) -> Vec<RemoteEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Remote(effect) => Some(effect),
            _ => None,
        })
        .collect()
}

fn press(app: &mut LiveApp, intent: RemoteIntent) -> Vec<RemoteEffect> {
    remote::intent(app, intent);
    remote_effects(app)
}

fn row(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

#[test]
fn turning_on_asks_first_then_enables_and_turning_off_does_not_ask() {
    let mut app = signed_in();
    heard(
        &mut app,
        &json!({"enabled": false, "confirmed": false, "status": "off"}),
    );
    assert_eq!(page_model(&app).relay, RelayState::Off);
    assert_eq!(press(&mut app, RemoteIntent::Toggle), Vec::new());
    assert!(page_model(&app).asking);
    assert_eq!(press(&mut app, RemoteIntent::CancelEnable), Vec::new());
    assert!(!page_model(&app).asking);
    press(&mut app, RemoteIntent::Toggle);
    assert_eq!(
        press(&mut app, RemoteIntent::ConfirmEnable),
        vec![RemoteEffect::SetEnabled(true)]
    );
    assert!(page_model(&app).busy);
    remote::on_event(&mut app, RemoteEvent::Done(Ok(())));
    heard(&mut app, &json!({"status": "connecting"}));
    assert_eq!(page_model(&app).relay, RelayState::Connecting);
    assert_eq!(
        press(&mut app, RemoteIntent::Toggle),
        vec![RemoteEffect::SetEnabled(false)]
    );
}

#[test]
fn a_confirmed_switch_turns_on_without_asking_again() {
    let mut app = signed_in();
    heard(
        &mut app,
        &json!({"enabled": false, "confirmed": true, "status": "off"}),
    );
    assert_eq!(
        press(&mut app, RemoteIntent::Toggle),
        vec![RemoteEffect::SetEnabled(true)]
    );
    assert!(!page_model(&app).asking);
}

#[test]
fn a_pairing_code_counts_down_expires_and_is_made_again() {
    let mut app = signed_in();
    heard(&mut app, &json!({}));
    assert_eq!(
        press(&mut app, RemoteIntent::Pair),
        vec![RemoteEffect::Pair]
    );
    assert_eq!(page_model(&app).pairing, PairingPanel::Creating);
    remote::on_event(&mut app, RemoteEvent::Paired(Ok(())));
    let now = app.remote.now_ms;
    let expires = u64::try_from(now + 90_000).unwrap_or(0);
    heard(
        &mut app,
        &json!({"pairing": {"qr": "sprp1.code", "expires_ms": expires}}),
    );
    assert!(remote_effects(&mut app).contains(&RemoteEffect::Tick));
    let now = app.remote.now_ms;
    let PairingPanel::Shown(shown) = page_model(&app).pairing else {
        panic!("no code shown");
    };
    assert_eq!(shown.payload, "sprp1.code");
    assert_eq!(shown.code, "sprp1.code");
    assert!(shown.seconds_left > 85 && shown.seconds_left <= 90);
    remote::on_event(&mut app, RemoteEvent::Ticked(now + 30_000));
    assert!(remote_effects(&mut app).contains(&RemoteEffect::Tick));
    let PairingPanel::Shown(later) = page_model(&app).pairing else {
        panic!("the code went early");
    };
    assert!(later.seconds_left < shown.seconds_left);
    remote::intent(&mut app, RemoteIntent::CopyCode);
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Copy(text) if text == "sprp1.code"))
    );
    remote::on_event(&mut app, RemoteEvent::Ticked(now + 91_000));
    assert!(remote_effects(&mut app).is_empty(), "no tick past the end");
    assert_eq!(page_model(&app).pairing, PairingPanel::Expired);
    assert_eq!(
        press(&mut app, RemoteIntent::RefreshPairing),
        vec![RemoteEffect::Pair]
    );
    assert_eq!(
        press(&mut app, RemoteIntent::ClosePairing),
        vec![RemoteEffect::CancelPairing]
    );
}

#[test]
fn a_refused_pairing_is_named() {
    let mut app = signed_in();
    heard(&mut app, &json!({}));
    press(&mut app, RemoteIntent::Pair);
    remote::on_event(
        &mut app,
        RemoteEvent::Paired(Err(remote::PairFailure::Refused)),
    );
    assert_eq!(page_model(&app).pairing, PairingPanel::Refused);
}

#[test]
fn a_paired_phone_appears_with_its_presence_and_is_renamed() {
    let mut app = signed_in();
    heard(&mut app, &json!({"phones": [phone(PHONE, "Pixel", true)]}));
    let model = page_model(&app);
    assert_eq!(model.phones.len(), 1);
    assert_eq!(model.phones[0].id, row(PHONE));
    assert!(model.phones[0].online);
    assert!(model.can_pair());
    assert_eq!(
        press(&mut app, RemoteIntent::Rename(row(PHONE))),
        Vec::new()
    );
    assert_eq!(app.remote.name.text, "Pixel");
    app.remote.name = TextEdit::new("  ");
    assert_eq!(press(&mut app, RemoteIntent::SaveRename), Vec::new());
    assert!(page_model(&app).rename_empty);
    app.remote.name = TextEdit::new("Work phone");
    assert_eq!(
        press(&mut app, RemoteIntent::SaveRename),
        vec![RemoteEffect::Rename {
            phone: row(PHONE),
            name: "Work phone".to_owned()
        }]
    );
    assert!(page_model(&app).renaming.is_none());
    heard(
        &mut app,
        &json!({"phones": [phone(PHONE, "Pixel", false)], "audit": [
            {"at": 1, "count": 1, "since": 1, "phone": "Pixel", "event": "disconnected"}
        ]}),
    );
    let model = page_model(&app);
    assert!(!model.phones[0].online);
    assert!(model.phones[0].last_seen.is_some());
}

#[test]
fn revoking_one_asks_then_removes_and_all_takes_every_phone() {
    let mut app = signed_in();
    let two = json!({"phones": [phone(PHONE, "Pixel", true), phone(OTHER, "iPad", false)]});
    heard(&mut app, &two);
    assert_eq!(
        press(&mut app, RemoteIntent::Revoke(row(PHONE))),
        Vec::new()
    );
    assert_eq!(page_model(&app).revoking, Some(RevokeAsk::One(row(PHONE))));
    assert_eq!(press(&mut app, RemoteIntent::CancelRevoke), Vec::new());
    press(&mut app, RemoteIntent::Revoke(row(PHONE)));
    assert_eq!(
        press(&mut app, RemoteIntent::ConfirmRevoke),
        vec![RemoteEffect::Revoke(vec![row(PHONE)])]
    );
    remote::on_event(&mut app, RemoteEvent::Done(Ok(())));
    heard(&mut app, &json!({"phones": [phone(OTHER, "iPad", false)]}));
    assert_eq!(page_model(&app).phones.len(), 1);
    heard(&mut app, &two);
    press(&mut app, RemoteIntent::RevokeAll);
    assert_eq!(page_model(&app).revoking, Some(RevokeAsk::All));
    assert_eq!(
        press(&mut app, RemoteIntent::ConfirmRevoke),
        vec![RemoteEffect::Revoke(vec![row(PHONE), row(OTHER)])]
    );
}

#[test]
fn an_unreachable_relay_is_retried_and_each_failure_is_named() {
    let mut app = signed_in();
    heard(&mut app, &json!({"status": "error", "failure": "offline"}));
    assert_eq!(page_model(&app).relay, RelayState::Unreachable);
    assert_eq!(
        press(&mut app, RemoteIntent::Retry),
        vec![RemoteEffect::SetEnabled(true)]
    );
    heard(&mut app, &json!({"status": "error", "failure": "refused"}));
    assert_eq!(page_model(&app).relay, RelayState::Refused);
    heard(
        &mut app,
        &json!({"enabled": false, "status": "error", "failure": "insecure"}),
    );
    assert_eq!(page_model(&app).relay, RelayState::Insecure);
    heard(&mut app, &json!({"status": "idle"}));
    assert_eq!(page_model(&app).relay, RelayState::Idle);
}

#[test]
fn signed_out_remote_control_is_not_offered() {
    let mut app = signed_in();
    heard(&mut app, &json!({"instance": null, "status": "idle"}));
    assert_eq!(
        page_model(&app).relay,
        RelayState::NotOffered(RemoteNotOffered::SignedOut)
    );
    assert!(!page_model(&app).can_pair());
}

#[test]
fn a_changed_desktop_key_is_held_until_acknowledged() {
    let mut app = signed_in();
    heard(&mut app, &json!({}));
    assert!(page_model(&app).key_changed.is_none());
    heard(&mut app, &json!({"fingerprint": "99:88"}));
    assert_eq!(page_model(&app).key_changed.as_deref(), Some("99:88"));
    press(&mut app, RemoteIntent::AcknowledgeKey);
    assert!(page_model(&app).key_changed.is_none());
    heard(&mut app, &json!({"fingerprint": "99:88"}));
    assert!(page_model(&app).key_changed.is_none());
}

#[test]
fn a_shared_session_shows_the_live_line_opens_and_stops() {
    let mut app = signed_in();
    heard(&mut app, &json!({"phones": [phone(PHONE, "Pixel", true)]}));
    let shared = session(7);
    let at = RowRef(shared.as_str().to_owned());
    app.remote.shares = vec![LiveShare {
        session: at.clone(),
        title: "Release notes".to_owned(),
        phone: "Pixel".to_owned(),
    }];
    assert_eq!(page_model(&app).live.len(), 1);
    remote::intent(&mut app, RemoteIntent::OpenShared(at.clone()));
    assert_eq!(app.page, Page::Session);
    assert_eq!(app.current(), Some(&shared));
    remote::intent(&mut app, RemoteIntent::StopSharing(at));
    assert_eq!(page_model(&app).live, Vec::new());
}

#[test]
fn the_page_opens_from_the_palette_and_lists_its_commands() {
    let mut app = signed_in();
    heard(&mut app, &json!({"phones": [phone(PHONE, "Pixel", true)]}));
    let entries = remote::palette_entries(&app);
    assert_eq!(entries.len(), 1);
    assert!(remote::run_palette(&mut app, &entries[0].id));
    assert!(remote::is_open(&app));
    let listed = remote::palette_entries(&app);
    assert!(listed.len() > 10, "{}", listed.len());
    let revoke = listed
        .iter()
        .find(|e| e.label.contains("Revoke") && !e.label.contains("all"))
        .map(|e| e.id.clone());
    if let Some(id) = revoke {
        assert!(remote::run_palette(&mut app, &id));
        assert_eq!(page_model(&app).revoking, Some(RevokeAsk::One(row(PHONE))));
    }
    assert!(!remote::run_palette(&mut app, "Session:x"));
}
