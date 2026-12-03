// The remote control page on the page scaffold: the title and its one
// line, the connection card holding the switch row and the relay row, Pair
// at its own width with a reason while it waits, the phones card with its
// empty state, the security card, and sentences that read whole when no
// instance name is known.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::remote::{
    PairingPanel, REMOTE_PAGE_KEY, RelayState, RemoteHost, RemoteIntent, RemoteLoad,
    RemoteNotOffered, RemotePageModel, remote_page,
};

use crate::views_support::{BRAND, REGULAR, assert_labelled, find, has, run, tokens};

struct App {
    page: RemotePageModel,
    name: TextEdit,
}

fn send(_: &mut App, _: RemoteIntent) {}

const fn name(app: &mut App) -> &mut TextEdit {
    &mut app.name
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(BRAND, false);
    let mut layer = Vec::new();
    let host = RemoteHost {
        send,
        name: &app.name,
        edit: name,
    };
    root(
        remote_page(t, &app.page, host, SizeClass::Regular, &mut layer),
        layer,
    )
}

fn app(instance: &str, relay: RelayState) -> App {
    App {
        page: RemotePageModel {
            load: RemoteLoad::Ready,
            enabled: true,
            instance: instance.to_owned(),
            relay,
            fingerprint: Some("A1B2 C3D4".to_owned()),
            ..RemotePageModel::default()
        },
        name: TextEdit::default(),
    }
}

fn texts(rt: &Runtime<App>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.text)
        .collect()
}

#[test]
fn remote_the_page_has_a_title_a_line_and_its_section_cards() {
    let rt = run(
        app("demo.systemprompt.io", RelayState::Connected),
        view,
        REGULAR,
        false,
    );
    assert_labelled(&rt);
    for key in [
        "remote-page-title",
        "remote-page-description",
        "group-remote-connection",
        "remote-toggle-row",
        "remote-relay",
        "remote-pairing",
        "remote-phones",
        "remote-security",
        "remote-fingerprint",
    ] {
        assert!(has(&rt, key), "{key}");
    }
    assert_eq!(find(&rt, REMOTE_PAGE_KEY).role, "main");
}

#[test]
fn remote_pair_keeps_its_own_width_and_says_why_it_waits() {
    let rt = run(
        app("demo.systemprompt.io", RelayState::Connected),
        view,
        REGULAR,
        false,
    );
    let pair = find(&rt, "remote-pair").rect[2];
    let card = find(&rt, "remote-pairing").rect[2];
    assert!(pair * 2.0 < card, "Pair spans {pair} of {card}");
    let rt = run(
        app("demo.systemprompt.io", RelayState::Connecting),
        view,
        REGULAR,
        false,
    );
    assert!(has(&rt, "remote-pair-waiting"));
    let pair = find(&rt, "remote-pair").rect[2];
    let card = find(&rt, "remote-pairing").rect[2];
    assert!(pair * 2.0 < card, "the waiting Pair spans {pair} of {card}");
}

#[test]
fn remote_no_phone_shows_the_empty_state_in_the_phones_card() {
    let rt = run(
        app("demo.systemprompt.io", RelayState::Connected),
        view,
        REGULAR,
        false,
    );
    assert!(has(&rt, "remote-phones-empty"));
    assert!(has(&rt, "remote-phones-empty-title"));
    assert!(!has(&rt, "remote-revoke-all"));
}

#[test]
fn remote_with_no_instance_name_every_sentence_keeps_its_subject() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        for relay in [
            RelayState::NotOffered(RemoteNotOffered::SignedOut),
            RelayState::Connecting,
            RelayState::Connected,
            RelayState::Unreachable,
            RelayState::Refused,
        ] {
            for pairing in [PairingPanel::Closed, PairingPanel::Refused] {
                let mut a = app("", relay);
                a.page.locale = locale;
                a.page.pairing = pairing.clone();
                let rt = run(a, view, REGULAR, false);
                assert!(has(&rt, "remote-relay"));
                for line in texts(&rt) {
                    assert!(!line.starts_with(' '), "{locale:?}: {line:?}");
                    assert!(!line.contains(" ,"), "{locale:?}: {line:?}");
                    assert!(!line.contains("{{"), "{locale:?}: {line:?}");
                }
            }
        }
    }
    let rt = run(
        app("", RelayState::NotOffered(RemoteNotOffered::SignedOut)),
        view,
        REGULAR,
        false,
    );
    assert!(
        texts(&rt)
            .iter()
            .any(|l| l == "This instance does not offer remote control.")
    );
}
