// Every optional frame control can be left out by the host: it is not
// drawn, not a tab stop, and neither its chord nor its palette entry
// reaches the host. A session list that failed says so with its cause and
// a Retry.

use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods};
use systemprompt_ui_views::frame::{
    FrameIntent, FrameOffers, SizeClass, frame_key, palette_entries,
};

use crate::common::{
    BRAND, DESKTOP, Host, PHONE, Run, find, frame_view, has, matrix, run, sidebar_view,
    titlebar_view,
};

fn left_out(f: impl Fn(&mut FrameOffers)) -> Host {
    let mut host = Host::new(BRAND, false);
    f(&mut host.offers);
    host.open = false;
    host
}

#[test]
fn everything_is_drawn_by_default() {
    let mut host = Host::new(BRAND, false);
    host.open = false;
    let rt = run(host, titlebar_view, DESKTOP);
    for key in ["project-switcher", "open-palette", "sync"] {
        assert!(has(&rt, key), "{key} is missing by default");
    }
    let rt = run(Host::new(BRAND, false), sidebar_view, DESKTOP);
    assert!(has(&rt, "instance") && has(&rt, "sync"));
}

#[test]
fn each_title_bar_control_can_be_left_out_alone() {
    let cases: [(&str, fn(&mut FrameOffers)); 3] = [
        ("project-switcher", |o| o.project_switcher = false),
        ("open-palette", |o| o.palette = false),
        ("sync", |o| o.status = false),
    ];
    for (key, off) in cases {
        let rt = run(left_out(off), titlebar_view, DESKTOP);
        assert!(!has(&rt, key), "{key} is drawn though left out");
        assert!(
            !rt.elements()
                .iter()
                .any(|e| e.focusable && e.key.as_deref() == Some(key)),
            "{key} is still a tab stop"
        );
        for other in ["project-switcher", "open-palette", "sync"] {
            if other != key {
                assert!(has(&rt, other), "leaving out {key} took {other} with it");
            }
        }
    }
}

#[test]
fn the_instance_and_status_can_be_left_out_of_the_sidebar_foot() {
    for size in [SizeClass::Regular, SizeClass::Compact] {
        let mut host = Host::new(BRAND, false);
        host.size = size;
        host.offers.instance = false;
        let window = if size.is_compact() { PHONE } else { DESKTOP };
        let rt = run(host, sidebar_view, window);
        assert!(!has(&rt, "instance") && has(&rt, "sync"), "{size:?}");
        let mut host = Host::new(BRAND, false);
        host.size = size;
        host.offers.status = false;
        let rt = run(host, sidebar_view, window);
        assert!(has(&rt, "instance") && !has(&rt, "sync"), "{size:?}");
    }
}

fn chord(c: char) -> KeyEvent {
    KeyEvent {
        key: Key::Command(c),
        mods: Mods {
            cmd: true,
            ctrl: !cfg!(target_os = "macos"),
            ..Mods::default()
        },
    }
}

#[test]
fn a_left_out_control_has_no_chord_and_no_palette_entry() {
    let offers = FrameOffers {
        project_switcher: false,
        palette: false,
        instance: false,
        status: false,
    };
    let ids: Vec<String> = palette_entries(offers).into_iter().map(|e| e.id).collect();
    for gone in ["OpenProjectSwitcher", "OpenInstance", "ShowStatus", "FixSync"] {
        assert!(!ids.iter().any(|i| i == gone), "{gone} in {ids:?}");
    }
    assert!(ids.iter().any(|i| i == "NewSession"));
    let mut host = Host::new(BRAND, false);
    for c in ['k', 'o'] {
        assert!(!frame_key(&mut host, &chord(c), offers, crate::common::apply));
    }
    assert!(host.intents.is_empty(), "{:?}", host.intents);
    assert!(frame_key(&mut host, &chord('n'), offers, crate::common::apply));
}

#[test]
fn a_failed_session_list_says_why_and_offers_retry() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.failed = Some("the instance is unreachable".to_owned());
        let muted = host.tokens().kit.c.text_muted;
        let mut rt = run(host, sidebar_view, DESKTOP);
        let line = find(&rt, "sessions-failed-cause");
        assert_eq!(line.role, "status");
        assert!(line.text.as_deref().is_some_and(|t| t.contains("unreachable")));
        assert_eq!(line.text_color, Some(muted));
        assert!(!has(&rt, "session-list"), "no stale list beside the failure");
        let retry = find(&rt, "retry-sessions");
        assert!(retry.text.is_none(), "an icon, named in its tooltip");
        assert!(retry.help.as_deref().is_some_and(|h| h.contains("Reload sessions")));
        Run::tap(&mut rt, "retry-sessions");
        rt.frame(0.0);
        rt.update(|host, _| assert_eq!(host.intents, [FrameIntent::RetrySessions]));
    }
}

#[test]
fn openers_are_expanded_while_their_popup_is_open() {
    let mut host = Host::new(BRAND, false);
    host.open = false;
    let rt = run(host, frame_view, DESKTOP);
    for key in ["project-switcher", "open-palette", "sync"] {
        assert_eq!(find(&rt, key).expanded, Some(false), "{key}");
    }
}
