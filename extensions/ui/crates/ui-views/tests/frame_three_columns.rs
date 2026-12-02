// The frame's three columns at Regular and Wide, driven through the real
// frame(): the sidebar, the conversation and the working pane in every
// combination of open sides, the title bar's two toggles, the side chords
// raised as working pane intents, a whole page that keeps the sidebar and
// drops the pane, the reading order, and at Compact the drawer and the
// pushed pane.
#![expect(clippy::panic, reason = "a test helper fails by panicking")]

use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::frame::work::WorkIntent;
use systemprompt_ui_views::frame::{FrameIntent, SizeClass};

use crate::common::{BRAND, DESKTOP, Host, PHONE, WIDE, find, frame_view, has, run};

const SIZES: [(SizeClass, (f32, f32)); 2] =
    [(SizeClass::Regular, DESKTOP), (SizeClass::Wide, WIDE)];

fn host(size: SizeClass, sidebar: bool, pane: bool) -> Host {
    let mut host = Host::new(BRAND, false);
    host.size = size;
    host.open = sidebar;
    host.pane = pane;
    host
}

fn index(rt: &Runtime<Host>, key: &str) -> usize {
    rt.elements()
        .iter()
        .position(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element keyed {key}"))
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
fn every_combination_of_open_sides_draws_its_columns_and_toggles() {
    for (size, window) in SIZES {
        for (sidebar, pane) in [(false, false), (true, false), (false, true), (true, true)] {
            let rt = run(host(size, sidebar, pane), frame_view, window);
            let case = format!("{size:?} sidebar {sidebar} pane {pane}");
            assert!(has(&rt, "column-chat"), "{case}: no conversation");
            assert_eq!(has(&rt, "column-sidebar"), sidebar, "{case}");
            assert_eq!(has(&rt, "column-pane"), pane, "{case}");
            assert_eq!(has(&rt, "pane-body"), pane, "{case}");
            for (key, open) in [("toggle-sidebar", sidebar), ("toggle-pane", pane)] {
                let toggle = find(&rt, key);
                assert!(
                    toggle.path.contains("titlebar"),
                    "{case}: {key} at {}",
                    toggle.path
                );
                assert_eq!(toggle.expanded, Some(open), "{case}: {key}");
            }
            for gone in ["tabs", "side-tabs", "inspector", "titlebar-brand"] {
                assert!(!has(&rt, gone), "{case}: {gone} is drawn");
            }
            if sidebar {
                let side = find(&rt, "column-sidebar");
                let chat = find(&rt, "column-chat");
                assert!(side.rect[0] + side.rect[2] <= chat.rect[0] + 0.5, "{case}");
            }
            if pane {
                let chat = find(&rt, "column-chat");
                let pane = find(&rt, "column-pane");
                assert!(chat.rect[0] + chat.rect[2] <= pane.rect[0] + 0.5, "{case}");
                assert!(pane.rect[0] + pane.rect[2] <= window.0 + 0.5, "{case}");
            }
        }
    }
}

#[test]
fn the_side_chords_raise_the_working_pane_intents() {
    for (size, window) in SIZES {
        let host = host(size, true, false);
        let row = format!("session-{}", host.ids[0].as_str());
        let mut rt = run(host, frame_view, window);
        rt.update(move |_, tx| tx.focus(row, true));
        rt.frame(0.0);
        rt.key(chord('i'));
        rt.frame(0.0);
        rt.key(chord('b'));
        rt.frame(0.0);
        rt.update(|host, _| {
            assert_eq!(
                host.intents,
                [
                    FrameIntent::Work(WorkIntent::TogglePane),
                    FrameIntent::Work(WorkIntent::ToggleSidebar),
                ],
                "{size:?}"
            );
            assert!(!host.open && host.pane, "{size:?}");
        });
        assert!(!has(&rt, "column-sidebar") && has(&rt, "column-pane"));
    }
}

// Why: the host decides whether a whole page has a pane (Home keeps it,
// Settings hands none), so the frame draws exactly what it is handed.
#[test]
fn a_whole_page_keeps_the_sidebar_and_draws_the_pane_only_when_handed_one() {
    for (size, window) in SIZES {
        let mut bare = host(size, true, false);
        bare.full_page = true;
        let rt = run(bare, frame_view, window);
        assert!(has(&rt, "column-sidebar") && has(&rt, "page"), "{size:?}");
        for gone in ["column-pane", "divider-pane", "pane-body"] {
            assert!(!has(&rt, gone), "{size:?}: {gone} with no pane handed");
        }
        let mut home = host(size, true, true);
        home.full_page = true;
        let rt = run(home, frame_view, window);
        assert!(
            has(&rt, "page") && has(&rt, "column-pane"),
            "{size:?}: Home's pane"
        );
    }
}

// Tree order is reading order: the title bar, the sidebar, the
// conversation, its composer, then the working pane.
#[test]
fn focus_runs_title_bar_sidebar_conversation_composer_pane() {
    for (size, window) in SIZES {
        let mut host = host(size, true, true);
        host.selected = Some(0);
        host.header = Some(host.ready(0));
        let rt = run(host, frame_view, window);
        let keys = ["titlebar", "sidebar", "main", "composer", "column-pane"];
        let order = keys.map(|k| index(&rt, k));
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{size:?}: {order:?}");
        let first = rt
            .elements()
            .into_iter()
            .find(|e| e.focusable && !e.exiting)
            .and_then(|e| e.key);
        assert_eq!(first.as_deref(), Some("toggle-sidebar"), "{size:?}");
    }
}

#[test]
fn compact_keeps_the_drawer_and_pushes_the_pane() {
    let rt = run(host(SizeClass::Compact, true, false), frame_view, PHONE);
    assert!(has(&rt, "nav-drawer") && has(&rt, "sidebar"));
    for gone in [
        "column-sidebar",
        "column-chat",
        "column-pane",
        "divider-sidebar",
    ] {
        assert!(!has(&rt, gone), "{gone} at Compact");
    }
    let rt = run(host(SizeClass::Compact, false, true), frame_view, PHONE);
    let page = find(&rt, "pane-page");
    assert!(
        (page.rect[2] - PHONE.0).abs() < 0.5,
        "the pane is a pushed page"
    );
    assert!(has(&rt, "pane-body") && has(&rt, "pane-back"));
    assert!(find(&rt, "toggle-pane").path.contains("titlebar"));
}
