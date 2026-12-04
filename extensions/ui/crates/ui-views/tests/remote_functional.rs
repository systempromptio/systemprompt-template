use systemprompt_ui_views::components::theme::rune::{Cx, El, ElementInfo, Key, Runtime, TextEdit};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::remote::{
    PairedPhone, REMOTE_PAGE_KEY, RelayState, RemoteHost, RemoteIntent, RemoteLoad,
    RemotePageModel, RemotePlatform, remote_page,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{BRAND, find, focused, has, press, read, run, tokens};

struct App {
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

fn phone(id: &str, online: bool) -> PairedPhone {
    PairedPhone {
        id: RowRef(id.to_owned()),
        name: format!("Phone {id}"),
        platform: RemotePlatform::Ios,
        online,
        last_seen: online.then(|| "2 minutes ago".to_owned()),
        paired: "24/11/2026".to_owned(),
    }
}

fn app() -> App {
    App {
        page: RemotePageModel {
            load: RemoteLoad::Ready,
            enabled: true,
            instance: "demo.systemprompt.io".to_owned(),
            relay: RelayState::Connected,
            fingerprint: Some("A1B2 C3D4 E5F6 0718".to_owned()),
            phones: vec![phone("p1", true), phone("p2", false)],
            ..RemotePageModel::default()
        },
        name: TextEdit::default(),
        sent: Vec::new(),
    }
}

fn sent(rt: &mut Runtime<App>) -> Vec<RemoteIntent> {
    read(rt, |a| a.sent.clone())
}

const WINDOW: (f32, f32) = (1000.0, 700.0);

fn is_card(key: &str) -> bool {
    key.ends_with("-card") || (key.starts_with("group-") && !key.ends_with("-rows"))
}

fn inside(els: &[ElementInfo], mut i: usize, card: usize) -> bool {
    while let Some(p) = els[i].parent {
        if p == card {
            return true;
        }
        i = p;
    }
    false
}

fn assert_fits<S: 'static>(rt: &Runtime<S>) {
    let els: Vec<ElementInfo> = rt.elements();
    let shown = |e: &ElementInfo| !e.exiting && e.rect[2] > 0.0;
    for e in els.iter().filter(|e| shown(e)) {
        let right = e.rect[0] + e.rect[2];
        assert!(right <= WINDOW.0 + 0.5, "{:?} ends at {right}", e.key);
    }
    for (c, card) in els.iter().enumerate() {
        let Some(key) = card.key.as_deref() else {
            continue;
        };
        if !is_card(key) || !shown(card) {
            continue;
        }
        let edge = card.rect[0] + card.rect[2] + 0.5;
        for (i, e) in els.iter().enumerate() {
            if shown(e) && inside(&els, i, c) {
                let right = e.rect[0] + e.rect[2];
                assert!(
                    right <= edge,
                    "{:?} ends at {right} past {key} at {edge}",
                    e.key
                );
            }
        }
    }
}

fn tab_to<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    for _ in 0..60 {
        if focused(rt).as_deref() == Some(key) {
            break;
        }
        press(rt, Key::Tab);
    }
    assert_eq!(focused(rt).as_deref(), Some(key));
}

#[test]
fn remote_functional_title_and_main_region_are_present() {
    let rt = run(app(), view, WINDOW, false);
    assert!(has(&rt, "remote-page-title"));
    assert_eq!(find(&rt, REMOTE_PAGE_KEY).role, "main");
}

#[test]
fn remote_functional_pair_is_reached_by_tab_and_space_pairs() {
    let mut rt = run(app(), view, WINDOW, false);
    tab_to(&mut rt, "remote-pair");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(sent(&mut rt), vec![RemoteIntent::Pair]);
}

#[test]
fn remote_functional_the_switch_is_reached_by_tab_and_space_toggles() {
    let mut rt = run(app(), view, WINDOW, false);
    tab_to(&mut rt, "remote-toggle");
    assert!(find(&rt, "remote-toggle").focused);
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(sent(&mut rt), vec![RemoteIntent::Toggle]);
}

#[test]
fn remote_functional_nothing_runs_past_its_card_or_the_window() {
    let rt = run(app(), view, WINDOW, false);
    assert_fits(&rt);
    let mut a = app();
    a.page.phones.clear();
    let rt = run(a, view, WINDOW, false);
    assert_fits(&rt);
}

#[test]
fn remote_functional_no_phone_draws_the_designed_empty_state() {
    let mut a = app();
    a.page.phones.clear();
    let rt = run(a, view, WINDOW, false);
    assert!(has(&rt, "remote-phones-empty"));
    assert!(has(&rt, "remote-phones-empty-title"));
    assert!(!has(&rt, "remote-revoke-all"));
}

#[test]
fn remote_functional_a_failed_load_says_why_and_retries() {
    let mut a = app();
    a.page.load = RemoteLoad::Failed {
        reason: "No answer".to_owned(),
    };
    let mut rt = run(a, view, WINDOW, false);
    assert!(has(&rt, "remote-failed"));
    assert!(!has(&rt, "remote-toggle"));
    assert_fits(&rt);
    tab_to(&mut rt, "remote-retry");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(sent(&mut rt), vec![RemoteIntent::Retry]);
}
