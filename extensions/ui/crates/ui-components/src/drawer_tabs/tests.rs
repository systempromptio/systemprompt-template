//! The tabbed drawer drawn: `DynWork`'s Drive drawer (tabs over one body,
//! the width clamped to its bounds through the grip, the chosen tab kept
//! across closing and size classes, a full page at Compact).

use super::{DrawerTab, DrawerTabs, DrawerTabsHost, DrawerTabsState};
use crate::locale::Locale;
use crate::row_editor::harness::{
    SIZE, click_named, element, field, find, focus, key, node, runtime, tokens,
};
use crate::size_class::SizeClass;
use crate::theme::rune::{Cx, El, Key, text};

struct State {
    drawer: DrawerTabsState,
    class: SizeClass,
}

impl DrawerTabsHost for State {
    fn drawer_tabs(&mut self) -> &mut DrawerTabsState {
        &mut self.drawer
    }
}

impl State {
    fn new(class: SizeClass) -> Self {
        Self {
            drawer: DrawerTabsState::new(400.0, 320.0, 720.0),
            class,
        }
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tokens();
    let mut layer = Vec::new();
    let body = text(format!("{:?}", s.drawer.tab())).key("tab-body");
    let main = text("Document").key("doc");
    let page = DrawerTabs::new("dw", SIZE.0)
        .tabs(DrawerTab::ALL.to_vec())
        .locale(Locale::En)
        .size_class(s.class)
        .reduced_motion(cx.is_reduced_motion())
        .opener("doc")
        .panes(main, body)
        .build::<State>(t, &s.drawer, &mut layer);
    crate::theme::rune_kit::root(page, layer)
}

#[test]
fn a_tab_shows_its_body_and_is_kept_across_closing() {
    let mut rt = runtime(State::new(SizeClass::Regular), view);
    click_named(&mut rt, "Comments");
    assert_eq!(rt.state.drawer.tab(), DrawerTab::Comments);
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "dw-body"), "name"), Some("Comments"));
    rt.state.drawer.set_open(false);
    rt.state.drawer.set_open(true);
    assert!(rt.state.drawer.is_open());
    assert_eq!(rt.state.drawer.tab(), DrawerTab::Comments);
}

#[test]
fn the_grip_clamps_the_width_to_its_bounds() {
    let mut rt = runtime(State::new(SizeClass::Wide), view);
    focus(&mut rt, "inspector-divider");
    for _ in 0..200 {
        key(&mut rt, Key::Left);
    }
    assert!((rt.state.drawer.pane().width() - 720.0).abs() < 0.5);
    for _ in 0..400 {
        key(&mut rt, Key::Right);
    }
    assert!((rt.state.drawer.pane().width() - 320.0).abs() < 0.5);
}

#[test]
fn compact_steps_to_a_full_page_that_escape_closes() {
    let mut rt = runtime(State::new(SizeClass::Compact), view);
    let page = element(&rt, "dw-drawer")
        .map(|e| e.rect)
        .unwrap_or_default();
    assert!((page[2] - SIZE.0).abs() < 0.5, "{page:?}");
    assert!(find(&rt.accessibility_json(), "dw-tabs").is_some());
    key(&mut rt, Key::Escape);
    assert!(!rt.state.drawer.page().is_open());
    assert!(element(&rt, "dw-drawer").is_none());
}

#[test]
fn the_tab_survives_a_step_between_size_classes() {
    let mut rt = runtime(State::new(SizeClass::Regular), view);
    click_named(&mut rt, "Versions");
    rt.state.class = SizeClass::Compact;
    crate::row_editor::harness::settle(&mut rt);
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "dw-body"), "name"), Some("Versions"));
}

#[test]
fn bounds_from_the_theme_hold_the_drawer_panel() {
    let state = DrawerTabsState::from_tokens(tokens());
    let pane = state.pane();
    assert!(pane.max_width() > pane.min_width());
    assert!(state.page().is_open());
    let mut state = state;
    state.page_mut().close();
    state.pane_mut().set_width(pane.min_width());
    state.select(DrawerTab::LinkedChats);
    assert_eq!(state.tab(), DrawerTab::LinkedChats);
}

#[test]
fn the_sharing_tab_shows_its_body_in_every_language() {
    let mut rt = runtime(State::new(SizeClass::Regular), view);
    rt.update(|s, _| s.drawer.select(DrawerTab::Sharing));
    rt.frame(0.0);
    assert_eq!(rt.state.drawer.tab(), DrawerTab::Sharing);
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "dw-body"), "name"), Some("Sharing"));
    assert_eq!(DrawerTab::ALL.last(), Some(&DrawerTab::Sharing));
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let word = super::strings::DrawerWords::Sharing;
        assert_ne!(crate::locale::Catalogue::text(word, locale), "");
    }
}
