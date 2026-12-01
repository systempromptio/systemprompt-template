// The window frame's layout: one bar across the top, the panel and the
// content on the window's ground, the gate over both, the compact frame's
// single column with its bottom navigation, the wide frame's inspector, and the
// window's chords.

use systemprompt_ui_views::components::theme::rune::{
    ElementInfo, Key, KeyEvent, Mods, Runtime, TouchPhase,
};
use systemprompt_ui_views::frame::{
    FrameIntent, FrameOffers, SessionMenuAction, SizeClass, frame_commands, frame_key,
    palette_entries,
};

use crate::common::{
    BRAND, DESKTOP, Host, PHONE, Run, WIDE, apply, assert_still, find, frame_view, has, height,
    matrix, run, width,
};

fn right(e: &ElementInfo) -> f32 {
    e.rect[0] + e.rect[2]
}

// One bar across the window's top, then the sidebar on the panel and the
// content on the window's own ground: no card, no inset, no outline; the
// sidebar's trailing hairline is the one divider.
#[test]
fn the_bar_spans_the_window_and_the_content_is_the_ground() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let t = host.tokens();
        let rt = run(host, frame_view, DESKTOP);
        assert_still(&rt);
        let (ground, panel, main, bar) = (
            find(&rt, "frame"),
            find(&rt, "sidebar"),
            find(&rt, "main"),
            find(&rt, "titlebar"),
        );
        assert_eq!(ground.fill, t.kit.c.bg_base);
        assert_eq!(panel.fill, t.kit.c.layer_01, "the sidebar is the panel");
        assert!(bar.rect[0] < 0.5 && (width(&bar) - DESKTOP.0).abs() < 0.5);
        assert!(
            panel.rect[1] >= bar.rect[1] + height(&bar) - 0.5,
            "the sidebar starts under the bar"
        );
        assert!(main.fill.a < 0.01, "the content is the window's ground");
        assert!(main.border_color.is_none() && main.radius < 0.5);
        assert!((main.rect[0] - right(&panel)).abs() < 0.5, "no inset");
        assert!((right(&main) - DESKTOP.0).abs() < 0.5);
        for gone in ["main-surface", "main-inset"] {
            assert!(!has(&rt, gone), "{gone}: a card in the window");
        }
        assert_eq!(panel.border_color, Some(t.kit.c.border_muted));
    }
}

// The bar keeps clear of the window's own buttons at its trailing edge
// (Windows), whose space the frame leaves at the caption's end.
#[test]
fn the_bar_keeps_clear_of_the_caption_buttons() {
    let mut host = Host::new(BRAND, false);
    host.caption_trailing = 138.0;
    host.selected = Some(0);
    host.header = Some(host.ready(0));
    let rt = run(host, frame_view, DESKTOP);
    let bar = find(&rt, "titlebar");
    assert!(
        right(&bar) <= DESKTOP.0 - 138.0 + 0.5,
        "bar ends at {}",
        right(&bar)
    );
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && e.path.contains("titlebar") && !e.exiting)
    {
        assert!(
            right(&e) <= DESKTOP.0 - 138.0 + 0.5,
            "{:?} at {:?}",
            e.key,
            e.rect
        );
    }
    assert!((width(&find(&rt, "caption-controls")) - 138.0).abs() < 0.5);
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
fn the_gate_is_the_whole_window() {
    let mut host = Host::new(BRAND, true);
    host.gated = true;
    let rt = run(host, frame_view, DESKTOP);
    assert!(has(&rt, "gate"));
    for gone in ["titlebar", "sidebar", "main"] {
        assert!(!has(&rt, gone), "{gone} shows behind the sign-in surface");
    }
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
        (width(&main) - PHONE.0).abs() < 0.5 && (main.scale - 1.0).abs() < 0.001,
        "the page is full bleed and holds still under the open drawer"
    );
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    host.open = false;
    let rt = run(host, frame_view, PHONE);
    assert!(
        !rt.elements()
            .iter()
            .any(|e| e.path.contains("nav-drawer") || e.path.contains("nav-scrim")),
        "shut, nothing of the drawer is in the tree"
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

// The kit's size classes read core's breakpoints, so the frame and core
// agree on every width: Wide from 1200 pt.
#[test]
fn wide_starts_at_cores_1200() {
    use systemprompt_screens::size_class as core;
    for width in [599.0, 600.0, 1199.0, 1200.0, 1600.0] {
        let ours = SizeClass::from_width(width);
        let theirs = core::SizeClass::from_width(width);
        assert_eq!(ours.is_compact(), theirs.is_compact(), "{width}");
        assert_eq!(ours.is_wide(), theirs == core::SizeClass::Wide, "{width}");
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
        find(&rt, "toggle-sidebar").inert,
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

// At Compact the details toggle is in the one toolbar row, beside the
// session's title.
#[test]
fn compact_details_toggle_is_in_the_toolbar_row() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    host.open = false;
    host.selected = Some(0);
    host.header = Some(host.ready(0));
    let rt = run(host, frame_view, PHONE);
    let toggle = find(&rt, "toggle-inspector");
    assert!(toggle.path.contains("titlebar"), "{}", toggle.path);
    assert!(find(&rt, "session-header").path.contains("titlebar"));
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
            frame_key(&mut host, &chord(c), FrameOffers::ALL, apply),
            "mod+{c} is consumed"
        );
        assert_eq!(host.intents, [want]);
    }
    let mut host = Host::new(BRAND, false);
    assert!(!frame_key(&mut host, &chord('z'), FrameOffers::ALL, apply));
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
        FrameIntent::FixSync(systemprompt_screens::governance::Fix::SyncNow),
        FrameIntent::NewSession,
        FrameIntent::ClearSearch,
        FrameIntent::SelectSession(id.clone()),
        FrameIntent::ToggleExpanded(id.clone()),
        FrameIntent::OpenPalette,
        FrameIntent::ToggleInspector,
        FrameIntent::OpenDestination("settings".to_owned()),
        FrameIntent::ShowStatus,
        FrameIntent::RetrySessions,
        FrameIntent::OpenHome,
        FrameIntent::SelectTab(id.clone()),
        FrameIntent::CloseTab(id.clone()),
        FrameIntent::NextTab,
        FrameIntent::PreviousTab,
        FrameIntent::SignOut,
        FrameIntent::CloseOtherTabs(id.clone()),
        FrameIntent::SessionAction(id, SessionMenuAction::Rename),
        FrameIntent::ConfirmDelete,
        FrameIntent::CancelDelete,
        FrameIntent::OpenChange("src/main.rs".to_owned()),
        FrameIntent::CloseChange,
        FrameIntent::ExpandFold(0),
        FrameIntent::ConfirmRevert,
        FrameIntent::CancelRevert,
        FrameIntent::Unrevert,
        FrameIntent::ConfirmRename,
        FrameIntent::CancelRename,
        FrameIntent::GoBack,
        FrameIntent::GoForward,
        FrameIntent::PrevSession,
        FrameIntent::NextSession,
        FrameIntent::PrevUnseen,
        FrameIntent::NextUnseen,
        FrameIntent::SearchSessions,
        FrameIntent::ReopenClosedTab,
        FrameIntent::ToggleFullscreen,
        FrameIntent::About,
        FrameIntent::ExportLogs,
        FrameIntent::Quit,
        FrameIntent::SetTabLayout(systemprompt_ui_views::frame::TabLayout::SideTabs),
        FrameIntent::ZoomIn,
        FrameIntent::ZoomOut,
        FrameIntent::ZoomReset,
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
    let palette = palette_entries(FrameOffers::ALL);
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

#[test]
fn layout_prefs_default_to_top_tabs_and_the_comfortable_column() {
    use systemprompt_ui_views::frame::{LayoutPrefs, TabLayout, TimelineWidth};
    let prefs = LayoutPrefs::default();
    assert_eq!(prefs.tabs, TabLayout::TopTabs);
    assert_eq!(prefs.timeline, TimelineWidth::Comfortable);
    assert!(prefs.side_open, "the side strip opens by default");
}
