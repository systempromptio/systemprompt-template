// The remote control page at every size, brand and scheme: the load
// states, the switch and its question, every relay state with retry where
// it applies, the pairing panel in each stage with the QR and typed code,
// the paired phones with rename and revoke, the security notes and the
// key-changed warning, the live line, and the words in each language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::remote::{
    LiveShare, PairedPhone, PairingPanel, REMOTE_LIVE_KEY, REMOTE_PAGE_KEY, RelayState, RemoteHost,
    RemoteIntent, RemoteLoad, RemoteNotOffered, RemotePageModel, RemotePlatform, RevokeAsk,
    ShownPairingCode, remote_bindings_in, remote_page,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{
    BRAND, COMPACT, REGULAR, assert_labelled, assert_still, find, has, matrix, run, sizes, tokens,
};

struct App {
    dark: bool,
    brand: systemprompt_ui_views::components::theme::Embedded,
    size: SizeClass,
    page: RemotePageModel,
    name: TextEdit,
    sent: Vec<RemoteIntent>,
}

fn send(app: &mut App, intent: RemoteIntent) {
    app.sent.push(intent);
}

const fn name(app: &mut App) -> &mut TextEdit {
    &mut app.name
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, app.dark);
    let mut layer = Vec::new();
    let host = RemoteHost {
        send,
        name: &app.name,
        edit: name,
    };
    let page = remote_page(t, &app.page, host, app.size, &mut layer);
    root(page, layer)
}

fn phone(id: &str, name: &str, online: bool) -> PairedPhone {
    PairedPhone {
        id: RowRef(id.to_owned()),
        name: name.to_owned(),
        platform: RemotePlatform::Ios,
        online,
        last_seen: online.then(|| "2 minutes ago".to_owned()),
        paired: "24/11/2026".to_owned(),
    }
}

fn shown() -> PairingPanel {
    PairingPanel::Shown(ShownPairingCode {
        payload: "dynwork://pair#sprp1_abcdef0123456789".to_owned(),
        code: "4F7K-29QX".to_owned(),
        seconds_left: 125,
        copied: false,
    })
}

fn app(size: SizeClass) -> App {
    App {
        dark: false,
        brand: BRAND,
        size,
        page: RemotePageModel {
            load: RemoteLoad::Ready,
            enabled: true,
            instance: "demo.systemprompt.io".to_owned(),
            relay: RelayState::Connected,
            fingerprint: Some("A1B2 C3D4 E5F6 0718".to_owned()),
            phones: vec![
                phone("p1", "Ed's iPhone", true),
                phone("p2", "Pixel", false),
            ],
            ..RemotePageModel::default()
        },
        name: TextEdit::default(),
        sent: Vec::new(),
    }
}

fn tap(rt: &mut Runtime<App>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

fn sent(rt: &mut Runtime<App>) -> Vec<RemoteIntent> {
    crate::views_support::read(rt, |a| a.sent.clone())
}

fn relays() -> Vec<RelayState> {
    vec![
        RelayState::Off,
        RelayState::Idle,
        RelayState::Connecting,
        RelayState::Connected,
        RelayState::Unreachable,
        RelayState::Refused,
        RelayState::Insecure,
        RelayState::NotOffered(RemoteNotOffered::NoRelay),
        RelayState::NotOffered(RemoteNotOffered::Policy),
        RelayState::NotOffered(RemoteNotOffered::SignedOut),
    ]
}

fn panels() -> Vec<PairingPanel> {
    vec![
        PairingPanel::Closed,
        PairingPanel::Creating,
        shown(),
        PairingPanel::Expired,
        PairingPanel::Refused,
        PairingPanel::Failed {
            reason: "No answer".to_owned(),
        },
    ]
}

#[test]
fn remote_the_page_draws_every_load_state_at_every_size() {
    let loads = [
        RemoteLoad::Loading,
        RemoteLoad::Ready,
        RemoteLoad::Offline,
        RemoteLoad::Failed {
            reason: "No answer".to_owned(),
        },
    ];
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in loads.clone() {
                let mut a = app(size);
                a.brand = brand;
                a.dark = dark;
                let ready = load == RemoteLoad::Ready;
                a.page.load = load;
                let rt = run(a, view, window, dark);
                assert_still(&rt);
                assert_labelled(&rt);
                assert!(has(&rt, REMOTE_PAGE_KEY));
                assert_eq!(has(&rt, "remote-toggle"), ready);
            }
        }
    }
    let mut a = app(SizeClass::Regular);
    a.page.load = RemoteLoad::Failed {
        reason: "No answer".to_owned(),
    };
    let rt = run(a, view, REGULAR, false);
    assert!(has(&rt, "remote-failed"));
}

#[test]
fn remote_every_relay_state_and_pairing_stage_draws_at_every_size() {
    for (size, window) in sizes() {
        for relay in relays() {
            for panel in panels() {
                let mut a = app(size);
                a.page.relay = relay;
                a.page.pairing = panel.clone();
                let rt = run(a, view, window, false);
                assert_still(&rt);
                assert_labelled(&rt);
                assert!(has(&rt, "remote-relay"));
                assert_eq!(
                    has(&rt, "remote-relay-retry"),
                    matches!(relay, RelayState::Unreachable | RelayState::Refused)
                );
                assert_eq!(
                    has(&rt, "remote-pair-qr"),
                    matches!(panel, PairingPanel::Shown(_))
                );
            }
        }
    }
}

#[test]
fn remote_turning_on_asks_first_and_off_hides_pairing() {
    let mut a = app(SizeClass::Regular);
    a.page.enabled = false;
    a.page.relay = RelayState::Off;
    a.page.asking = true;
    let mut rt = run(a, view, REGULAR, false);
    assert!(!has(&rt, "remote-pairing"));
    assert!(has(&rt, "remote-confirm-dialog"));
    tap(&mut rt, "remote-confirm-on");
    assert_eq!(sent(&mut rt), vec![RemoteIntent::ConfirmEnable]);
    let mut a = app(SizeClass::Regular);
    a.page.enabled = false;
    let mut rt = run(a, view, REGULAR, false);
    tap(&mut rt, "remote-toggle");
    assert_eq!(sent(&mut rt), vec![RemoteIntent::Toggle]);
}

#[test]
fn remote_the_pairing_panel_shows_code_countdown_and_steps_and_answers() {
    let mut a = app(SizeClass::Compact);
    a.page.pairing = shown();
    // Why: the host scrolls the page; a tall window keeps every press on screen.
    let mut rt = run(a, view, (COMPACT.0, COMPACT.1 * 3.0), false);
    for key in [
        "remote-pair-qr-code",
        "remote-pair-code",
        "remote-pair-expires",
        "remote-pair-steps",
    ] {
        assert!(has(&rt, key), "{key}");
    }
    let expires = find(&rt, "remote-pair-expires");
    assert!(expires.text.as_deref().is_some_and(|l| l.contains("2:05")));
    for (key, intent) in [
        ("remote-pair-copy", RemoteIntent::CopyCode),
        ("remote-pair-refresh", RemoteIntent::RefreshPairing),
        ("remote-pair-close", RemoteIntent::ClosePairing),
    ] {
        tap(&mut rt, key);
        assert_eq!(sent(&mut rt).last(), Some(&intent), "{key}");
    }
    let mut rt = run(app(SizeClass::Regular), view, REGULAR, false);
    tap(&mut rt, "remote-pair");
    assert_eq!(sent(&mut rt), vec![RemoteIntent::Pair]);
}

#[test]
fn remote_phones_rename_and_revoke_one_or_all_with_a_question() {
    let mut rt = run(
        app(SizeClass::Wide),
        view,
        crate::views_support::WIDE,
        false,
    );
    assert!(has(&rt, "remote-presence-p1") && has(&rt, "remote-revoke-all"));
    tap(&mut rt, "remote-rename-p1");
    tap(&mut rt, "remote-revoke-p2");
    tap(&mut rt, "remote-revoke-all");
    let p = |id: &str| RowRef(id.to_owned());
    assert_eq!(
        sent(&mut rt),
        vec![
            RemoteIntent::Rename(p("p1")),
            RemoteIntent::Revoke(p("p2")),
            RemoteIntent::RevokeAll
        ]
    );
    let mut a = app(SizeClass::Regular);
    a.page.renaming = Some(p("p1"));
    a.page.rename_empty = true;
    a.page.revoking = Some(RevokeAsk::One(p("p2")));
    let mut rt = run(a, view, REGULAR, false);
    assert_labelled(&rt);
    assert!(has(&rt, "remote-rename") && has(&rt, "remote-revoke-dialog"));
    tap(&mut rt, "remote-revoke-confirm");
    assert_eq!(sent(&mut rt), vec![RemoteIntent::ConfirmRevoke]);
    let mut a = app(SizeClass::Regular);
    a.page.phones.clear();
    let rt = run(a, view, REGULAR, false);
    assert!(has(&rt, "remote-phones-empty-glyph") && !has(&rt, "remote-revoke-all"));
}

#[test]
fn remote_security_notes_key_warning_and_live_sharing() {
    let mut a = app(SizeClass::Regular);
    a.page.key_changed = Some("Pixel".to_owned());
    a.page.live = vec![LiveShare {
        session: RowRef("s1".to_owned()),
        title: "Quarterly report".to_owned(),
        phone: "Ed's iPhone".to_owned(),
    }];
    let mut rt = run(a, view, REGULAR, false);
    assert_labelled(&rt);
    for key in [
        "remote-fingerprint",
        "remote-can",
        "remote-cannot",
        "remote-key-changed",
        REMOTE_LIVE_KEY,
    ] {
        assert!(has(&rt, key), "{key}");
    }
    tap(&mut rt, "remote-live-stop-0");
    tap(&mut rt, "remote-live-open-0");
    let s = RowRef("s1".to_owned());
    assert_eq!(
        sent(&mut rt),
        vec![
            RemoteIntent::StopSharing(s.clone()),
            RemoteIntent::OpenShared(s)
        ]
    );
}

#[test]
fn remote_every_language_names_every_command_and_draws() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(remote_bindings_in(locale).len(), 19);
        let mut a = app(SizeClass::Regular);
        a.page.locale = locale;
        a.page.pairing = shown();
        let rt = run(a, view, REGULAR, false);
        assert_labelled(&rt);
    }
}
