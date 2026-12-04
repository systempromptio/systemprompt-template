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
    RemoteNotOffered, RemotePageModel, ShownPairingCode, remote_page,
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

// Why: nothing in "Pair a phone" runs past its card: the line wraps, the
// code gives way in the middle with Copy beside it, the steps wrap.
#[test]
fn remote_the_pairing_card_holds_everything_inside_it() {
    let mut a = app("acme.example", RelayState::Connected);
    a.page.pairing = PairingPanel::Shown(ShownPairingCode {
        payload: "systemprompt://pair/acme.example/7f3a9c2e4b1d".to_owned(),
        code: "systemprompt://pair/acme.example/7f3a9c2e4b1d".to_owned(),
        seconds_left: 120,
        copied: false,
    });
    let rt = run(a, view, (REGULAR.0, REGULAR.1 * 2.0), false);
    let card = find(&rt, "remote-pairing").rect;
    let right = card[0] + card[2] + 0.5;
    for key in [
        "remote-pairing-description",
        "remote-pair-code",
        "remote-pair-copy",
        "remote-pair-step-open",
        "remote-pair-step-scan",
        "remote-pair-step-compare",
    ] {
        let r = find(&rt, key).rect;
        assert!(
            r[0] + r[2] <= right,
            "{key} ends at {} past {right}",
            r[0] + r[2]
        );
    }
    let code = find(&rt, "remote-pair-code").rect;
    let copy = find(&rt, "remote-pair-copy").rect;
    assert!(
        (code[1] - copy[1]).abs() < copy[3],
        "Copy sits beside the code"
    );
}

// Why: the code's label sits on its own line and the code reads whole, and
// at 1000x700 the small QR stays beside the code and steps rather than
// pushing them below it.
#[test]
fn remote_the_pairing_code_reads_whole_beside_a_small_qr() {
    let mut a = app("acme.example", RelayState::Connected);
    let whole = "systemprompt://pair/acme.example/7f3a9c2e4b1d";
    a.page.pairing = PairingPanel::Shown(ShownPairingCode {
        payload: whole.to_owned(),
        code: whole.to_owned(),
        seconds_left: 120,
        copied: false,
    });
    let rt = run(a, view, (1000.0, 700.0 * 2.0), false);
    assert!(has(&rt, "remote-pair-code-title"));
    assert_eq!(find(&rt, "remote-pair-code").text.as_deref(), Some(whole));
    let qr = find(&rt, "remote-pair-qr").rect;
    let beside = find(&rt, "remote-pair-beside").rect;
    assert!(beside[0] >= qr[0] + qr[2], "the steps sit beside the QR");
    let card = find(&rt, "remote-pairing").rect;
    assert!(beside[0] + beside[2] <= card[0] + card[2] + 0.5);
}
