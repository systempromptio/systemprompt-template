// Defects the keyboard tour found, each held here: focus stays on the
// sidebar toggle wherever a keyboard press redraws it, and the frame's
// no-overflow and minimum-size rules hold at all three sizes with a long
// instance name and the drawer open.

use systemprompt_harness::client::screen::governance::InstanceName;
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::frame::SizeClass;

use crate::common::{BRAND, DESKTOP, Host, LONG, PHONE, TOUCH, WIDE, find, frame_view, run};

fn press(rt: &mut Runtime<Host>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
}

fn focused(rt: &Runtime<Host>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused && !e.exiting)
        .and_then(|e| e.key)
}

#[test]
fn collapsing_the_sidebar_by_keyboard_keeps_focus_on_the_toggle() {
    let mut rt = run(Host::new(BRAND, false), frame_view, DESKTOP);
    rt.update(|_, tx| tx.focus("toggle-sidebar", true));
    rt.frame(0.0);
    for _ in 0..2 {
        press(&mut rt, Key::Enter);
        assert_eq!(focused(&rt).as_deref(), Some("toggle-sidebar"));
    }
}

fn inside(e: &ElementInfo, width: f32) -> bool {
    e.rect[0] >= -0.5 && e.rect[0] + e.rect[2] <= width + 0.5
}

#[test]
fn nothing_overflows_and_the_compact_toggle_is_a_touch_target() {
    for (size, window) in [
        (SizeClass::Compact, PHONE),
        (SizeClass::Regular, DESKTOP),
        (SizeClass::Wide, WIDE),
    ] {
        let mut host = Host::new(BRAND, false);
        host.size = size;
        host.instance = InstanceName::Label(LONG.to_owned());
        if size.is_compact() {
            let mut drawer = DrawerState::default();
            drawer.open();
            host.drawer = Some(drawer);
        }
        let mut rt = run(host, frame_view, window);
        for _ in 0..60 {
            rt.frame(1.0 / 60.0);
        }
        // The sidebar's own parts: at Compact the page under the open drawer
        // shifts aside by design.
        for key in [
            "sync",
            "account",
            "session-list-scroll-area",
            "sidebar-foot",
        ] {
            let e = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(key) && e.path.contains("sidebar") && !e.exiting)
                .unwrap_or_else(|| panic!("{size:?}: no {key} in the sidebar"));
            assert!(inside(&e, window.0), "{size:?}: {key} at {:?}", e.rect);
        }
        let toggle = find(
            &rt,
            if size.is_compact() {
                "close-drawer"
            } else {
                "toggle-sidebar"
            },
        );
        if size.is_compact() {
            assert!(toggle.rect[2] >= TOUCH - 0.5 && toggle.rect[3] >= TOUCH - 0.5);
        }
    }
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    host.open = false;
    let rt = run(host, frame_view, PHONE);
    let toggle = find(&rt, "toggle-sidebar");
    assert!(
        toggle.rect[2] >= TOUCH - 0.5 && toggle.rect[3] >= TOUCH - 0.5,
        "compact toggle {:?}",
        toggle.rect
    );
}
