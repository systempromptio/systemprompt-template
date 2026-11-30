// The window frame's layout: three layers (ground, panel, raised main
// surface), the gate over both, the compact frame's single column with its
// bottom navigation, the wide frame's inspector, and the window's chords.

use systemprompt_ui_views::components::theme::rune::{
    Cx, El, ElementInfo, Key, KeyEvent, Mods, Runtime, TouchPhase,
};
use systemprompt_ui_views::frame::{
    FrameIntent, SizeClass, frame_commands, frame_key, home, palette_entries,
};

use crate::common::{
    BRAND, DESKTOP, Host, PHONE, Run, WIDE, apply, assert_still, at, find, frame_view, has, height,
    matrix, run, width,
};

fn right(e: &ElementInfo) -> f32 {
    e.rect[0] + e.rect[2]
}

#[test]
fn the_frame_reads_as_three_layers() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let t = host.tokens();
        let rt = run(host, frame_view, DESKTOP);
        assert_still(&rt);
        let (ground, panel, surface) = (
            find(&rt, "frame"),
            find(&rt, "sidebar"),
            find(&rt, "main-surface"),
        );
        assert_eq!(
            ground.fill, t.kit.c.bg_base,
            "the title bar sits on the ground"
        );
        assert_eq!(panel.fill, t.kit.c.layer_01, "the sidebar is the panel");
        assert_eq!(
            surface.fill, t.kit.c.surface_raised,
            "the main area is raised"
        );
        let inset = t.layout.space.xs;
        assert!(surface.rect[0] >= right(&panel) + inset - 0.5);
        assert!(right(&surface) <= DESKTOP.0 - inset + 0.5);
        assert!(surface.rect[1] + height(&surface) <= DESKTOP.1 - inset + 0.5);
        let bar = find(&rt, "titlebar");
        assert!(
            surface.rect[1] >= bar.rect[1] + height(&bar) - 0.5,
            "the bar sits over the surface"
        );
        assert!(
            panel.rect[1] < 0.5,
            "the sidebar runs the window's full height"
        );
    }
}

#[test]
fn collapsed_the_sidebar_takes_no_width() {
    let mut host = Host::new(BRAND, false);
    host.open = false;
    let rt = run(host, frame_view, DESKTOP);
    assert!(width(&find(&rt, "sidebar")) < 0.5);
    assert!((width(&find(&rt, "main")) - DESKTOP.0).abs() < 0.5);
}

#[test]
fn the_gate_covers_everything_under_the_title_bar() {
    let mut host = Host::new(BRAND, true);
    host.gated = true;
    let rt = run(host, frame_view, DESKTOP);
    assert!(has(&rt, "gate") && has(&rt, "titlebar"));
    assert!(has(&rt, "sidebar"), "the sidebar stays the way around");
    assert!(!has(&rt, "main-surface"));
}

#[test]
fn compact_is_a_page_under_a_drawer() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    let rt = run(host, frame_view, PHONE);
    let (drawer, scrim, main) = (
        find(&rt, "nav-drawer"),
        find(&rt, "nav-scrim"),
        find(&rt, "main"),
    );
    assert_eq!(drawer.role, "dialog");
    assert!(
        (width(&drawer) - PHONE.0 * 0.85).abs() < 0.5,
        "about 85 percent wide"
    );
    assert!(drawer.rect[0].abs() < 0.5 && scrim.opacity > 0.99);
    assert!(
        (width(&main) - PHONE.0).abs() < 0.5,
        "the page is full bleed"
    );
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    host.open = false;
    let rt = run(host, frame_view, PHONE);
    let drawer = find(&rt, "nav-drawer");
    assert!(
        drawer.rect[0] + width(&drawer) < 0.5,
        "shut, it is off the page"
    );
    assert!(find(&rt, "nav-scrim").opacity < 0.01);
    assert!(
        !rt.elements()
            .iter()
            .any(|e| e.focusable && e.path.contains("nav-drawer"))
    );
}

#[test]
fn the_scrim_and_escape_close_the_drawer() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    let mut rt = run(host, frame_view, PHONE);
    // The scrim shows to the right of the drawer.
    rt.touch(1, TouchPhase::Started, PHONE.0 - 8.0, 400.0, 0.0);
    rt.touch(1, TouchPhase::Ended, PHONE.0 - 8.0, 400.0, 0.05);
    rt.frame(0.0);
    rt.update(|host, _| assert!(host.drawer.is_some_and(|d| !d.is_open())));
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    let mut rt = run(host, frame_view, PHONE);
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    rt.frame(0.0);
    rt.update(|host, _| assert!(host.drawer.is_some_and(|d| !d.is_open())));
}

#[test]
fn compact_pads_clear_of_the_safe_area() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    host.safe_area = [24.0, 0.0, 34.0, 0.0];
    let rt = run(host, frame_view, PHONE);
    assert!(find(&rt, "titlebar").rect[1] >= 24.0 - 0.5);
}

#[test]
fn wide_adds_the_inspector_after_the_main_area() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.size = SizeClass::Wide;
        host.inspector = true;
        let rt = run(host, frame_view, WIDE);
        let (main, inspector) = (find(&rt, "main"), find(&rt, "inspector"));
        assert_eq!(inspector.role, "complementary");
        assert!(inspector.rect[0] >= right(&main) - 0.5);
        assert!(right(&inspector) <= WIDE.0 + 0.5);
    }
    let mut host = Host::new(BRAND, false);
    host.inspector = true;
    let rt = run(host, frame_view, DESKTOP);
    let (main, panel) = (find(&rt, "main"), find(&rt, "inspector-drawer"));
    assert_eq!(panel.role, "dialog");
    assert!(
        panel.rect[0] < right(&main),
        "a regular window floats it over the main column"
    );
    assert!(
        (width(&main) - (DESKTOP.0 - width(&find(&rt, "sidebar")))).abs() < 0.5,
        "and keeps the column's width"
    );
    let mut host = Host::new(BRAND, false);
    host.inspector = true;
    host.size = SizeClass::Compact;
    host.open = false;
    let rt = run(host, frame_view, PHONE);
    let page = find(&rt, "inspector");
    assert!(
        (width(&page) - PHONE.0).abs() < 0.5,
        "a compact window pushes it as a page"
    );
}

#[test]
fn size_class_is_the_kits() {
    assert_eq!(SizeClass::from_width(WIDE.0), SizeClass::Wide);
    assert_eq!(SizeClass::from_width(1024.0), SizeClass::Regular);
    assert_eq!(SizeClass::from_width(PHONE.0), SizeClass::Compact);
}

// The kit's Wide starts at 1280 pt; core's SizeClass starts it at 1200. The
// frame reads the kit's, so a window between the two is Regular here (an
// overlay inspector) and Wide to core. This holds the kit's edge until the
// two agree.
#[test]
fn wide_starts_at_the_kits_1280_not_cores_1200() {
    assert_eq!(SizeClass::from_width(1200.0), SizeClass::Regular);
    assert_eq!(SizeClass::from_width(1279.0), SizeClass::Regular);
    assert_eq!(SizeClass::from_width(1280.0), SizeClass::Wide);
}

fn home_view(host: &Host, _: &mut Cx<Host>) -> El {
    home(host.tokens(), host.size)
}

// The greeting is the page's one large moment: the heading step over a
// muted line, which names the New session key only where there is a
// keyboard.
#[test]
fn the_home_greeting_is_a_heading_and_names_keys_only_on_a_desktop() {
    for (brand, dark) in matrix() {
        for (size, window) in [
            (SizeClass::Compact, PHONE),
            (SizeClass::Regular, DESKTOP),
            (SizeClass::Wide, WIDE),
        ] {
            let mut host = Host::new(brand, dark);
            host.size = size;
            let t = host.tokens();
            let rt = run(host, home_view, window);
            let title = at(&rt, "home/title");
            let line = at(&rt, "home/description");
            let (big, small) = (title.text_style.unwrap(), line.text_style.unwrap());
            assert!((big.size - t.headings.heading.size).abs() < 0.01);
            assert!(big.size > small.size, "the heading leads");
            assert_eq!(line.text_color, Some(t.kit.c.text_muted));
            let named = line
                .text
                .as_deref()
                .is_some_and(|l| l.contains('+') || l.contains('\u{2318}'));
            assert_eq!(named, !size.is_compact(), "{size:?}: {:?}", line.text);
        }
    }
}

fn index(rt: &Runtime<Host>, key: &str) -> Option<usize> {
    rt.elements()
        .iter()
        .position(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

// A screen reader meets the sidebar, then the main column, then the details,
// at every size; at Compact the pushed details page leaves the page under it
// inert, and the open drawer does the same.
#[test]
fn screen_reader_order_is_sidebar_main_inspector_at_every_size() {
    // The details are the kit's trailing drawer at Regular and a pane at Wide.
    for (size, window, panel) in [
        (SizeClass::Regular, DESKTOP, "inspector-drawer"),
        (SizeClass::Wide, WIDE, "inspector"),
    ] {
        let mut host = Host::new(BRAND, false);
        host.size = size;
        host.selected = Some(0);
        host.header = Some(host.ready(0));
        host.inspector = true;
        let rt = run(host, frame_view, window);
        let (side, main, details) = (
            index(&rt, "sidebar").unwrap(),
            index(&rt, "main").unwrap(),
            index(&rt, panel).unwrap(),
        );
        assert!(
            side < main && main < details,
            "{size:?}: {side} {main} {details}"
        );
    }
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    host.open = false;
    host.selected = Some(0);
    host.header = Some(host.ready(0));
    host.inspector = true;
    let rt = run(host, frame_view, PHONE);
    let (main, details) = (
        index(&rt, "main").unwrap(),
        index(&rt, "inspector").unwrap(),
    );
    assert!(main < details);
    assert!(
        find(&rt, "project-switcher").inert,
        "the page under the details is inert"
    );
    assert!(!find(&rt, "inspector-back").inert);
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    let rt = run(host, frame_view, PHONE);
    let (main, side) = (index(&rt, "main").unwrap(), index(&rt, "sidebar").unwrap());
    assert!(main < side, "the drawer layers over the page");
    assert!(
        find(&rt, "project-switcher").inert,
        "the page under the drawer is inert"
    );
}

fn pushed(rt_key: Option<Key>) -> Runtime<Host> {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    host.open = false;
    host.selected = Some(0);
    host.header = Some(host.ready(0));
    host.inspector = true;
    let mut rt = run(host, frame_view, PHONE);
    rt.frame(0.0);
    if let Some(key) = rt_key {
        rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        rt.frame(0.0);
    }
    rt
}

// The pushed details page leads with a way back that takes focus, and
// Escape, the system Back key and that button each return to the session.
#[test]
fn the_pushed_details_page_goes_back_on_escape_back_and_its_button() {
    let rt = pushed(None);
    let back = find(&rt, "inspector-back");
    assert_eq!(back.label.as_deref(), Some("Back to the session"));
    assert!(back.focused, "the way back takes focus on open");
    assert!(!has(&rt, "toggle-inspector") || find(&rt, "toggle-inspector").inert);
    for key in [Key::Escape, Key::BrowserBack] {
        let name = format!("{key:?}");
        let mut rt = pushed(Some(key));
        rt.update(|host, _| {
            assert!(!host.inspector, "{name} closes the details");
            assert_eq!(host.intents, [FrameIntent::ToggleInspector]);
        });
    }
    let mut rt = pushed(None);
    Run::tap(&mut rt, "inspector-back");
    rt.frame(0.0);
    rt.update(|host, _| assert!(!host.inspector));
}

// At Compact the details toggle rides on the session header.
#[test]
fn compact_details_toggle_is_on_the_header() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    host.open = false;
    host.selected = Some(0);
    host.header = Some(host.ready(0));
    let rt = run(host, frame_view, PHONE);
    let toggle = find(&rt, "toggle-inspector");
    assert!(toggle.path.contains("header-row"), "{}", toggle.path);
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
fn window_chords_send_their_intents() {
    let cases = [
        ('k', FrameIntent::OpenPalette),
        ('n', FrameIntent::NewSession),
        ('b', FrameIntent::ToggleSidebar),
        ('o', FrameIntent::OpenProjectSwitcher),
    ];
    for (c, want) in cases {
        let mut host = Host::new(BRAND, false);
        assert!(
            frame_key(&mut host, &chord(c), apply),
            "mod+{c} is consumed"
        );
        assert_eq!(host.intents, [want]);
    }
    let mut host = Host::new(BRAND, false);
    assert!(!frame_key(&mut host, &chord('z'), apply));
    assert!(host.intents.is_empty());
}

#[test]
fn the_frame_owns_the_palette_chord_while_focus_is_inside() {
    let host = Host::new(BRAND, false);
    let key = format!("session-{}", host.ids[0].as_str());
    let mut rt = run(host, frame_view, DESKTOP);
    rt.update(|_, tx| tx.focus(key.clone(), true));
    rt.frame(0.0);
    rt.key(chord('k'));
    rt.frame(0.0);
    rt.update(|host, _| assert_eq!(host.intents, [FrameIntent::OpenPalette]));
}

#[test]
fn every_intent_has_a_binding_or_a_palette_entry() {
    let host = Host::new(BRAND, false);
    let id = host.ids[0].clone();
    let all = [
        FrameIntent::ToggleSidebar,
        FrameIntent::OpenProjectSwitcher,
        FrameIntent::OpenInstance,
        FrameIntent::FixSync(systemprompt_harness::client::screen::governance::Fix::SyncNow),
        FrameIntent::NewSession,
        FrameIntent::ClearSearch,
        FrameIntent::SelectSession(id.clone()),
        FrameIntent::ToggleExpanded(id),
        FrameIntent::OpenPalette,
        FrameIntent::ToggleInspector,
        FrameIntent::OpenDestination("settings".to_owned()),
    ];
    let table = frame_commands();
    for intent in &all {
        let entry = table
            .iter()
            .find(|c| c.id == intent.command_id())
            .unwrap_or_else(|| panic!("{intent:?} is not in the command table"));
        assert!(!entry.label.is_empty() && !entry.group.is_empty());
    }
    for entry in table {
        assert!(
            all.iter().any(|i| i.command_id() == entry.id),
            "{} names no intent",
            entry.id
        );
        if let Some(spec) = entry.keybind {
            assert!(entry.keybind_label().is_some(), "{spec} does not parse");
        }
    }
    let palette = palette_entries();
    assert!(
        palette
            .iter()
            .any(|e| e.id == "NewSession" && e.keybind.is_some())
    );
    assert!(
        palette
            .iter()
            .any(|e| e.id == "OpenInstance" && e.keybind.is_none())
    );
}
