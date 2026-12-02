use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::drawer::{Drawer, DrawerSide, DrawerState};
use systemprompt_ui_components::theme::rune::{Cx, El, Key, col, text};
use systemprompt_ui_components::theme::rune_kit::root;

use crate::{by_role, field, focused, has_state, key, node, runtime, scheme_tokens, settle};

#[derive(Default)]
pub(crate) struct DrawerHost {
    pub drawer: DrawerState,
    pub side: DrawerSide,
}

pub(crate) fn view(s: &DrawerHost, cx: &mut Cx<DrawerHost>) -> El {
    let t = scheme_tokens(cx);
    let opener =
        ButtonProps::new("opener", "Sessions").view(t, |s: &mut DrawerHost| s.drawer.toggle());
    let mut layer = Vec::new();
    Drawer::new("sidebar", "Sessions")
        .side(s.side)
        .bind(|s: &mut DrawerHost| &mut s.drawer)
        .opener("opener")
        .reduced_motion(cx.is_reduced_motion())
        .child(text("Today").key("today"))
        .child(ButtonProps::new("first", "Refactor the parser").view(t, |_: &mut DrawerHost| {}))
        .build(t, &s.drawer, &mut layer);
    root(col().child(opener), layer)
}

#[test]
fn a_closed_drawer_is_not_in_the_tree_and_nothing_in_it_takes_focus() {
    let mut rt = runtime(DrawerHost::default(), view);
    assert!(by_role(&rt.accessibility_json(), "dialog").is_none());
    key(&mut rt, Key::Tab);
    key(&mut rt, Key::Tab);
    assert_ne!(focused(&rt).as_deref(), Some("first"));
}

#[test]
fn open_it_traps_focus_and_escape_returns_focus_to_the_opener() {
    let mut rt = runtime(DrawerHost::default(), view);
    key(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("opener"));
    key(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.drawer.is_open(), "Space presses the opener");
    let tree = rt.accessibility_json();
    let d = node(&tree, "sidebar-drawer");
    assert_eq!(field(d, "role"), Some("dialog"));
    assert_eq!(field(d, "name"), Some("Sessions"));
    assert!(has_state(d, "modal"), "{d:#}");
    for _ in 0..4 {
        key(&mut rt, Key::Tab);
        assert_eq!(
            focused(&rt).as_deref(),
            Some("first"),
            "focus left the drawer"
        );
    }
    key(&mut rt, Key::Escape);
    assert!(!rt.state.drawer.is_open());
    settle(&mut rt);
    assert_eq!(focused(&rt).as_deref(), Some("opener"));
}

#[test]
fn a_tap_on_the_scrim_closes_it_and_the_content_goes() {
    let mut s = DrawerHost::default();
    s.drawer.open();
    let mut rt = runtime(s, view);
    let (x, y) = (crate::SIZE.0 - 8.0, crate::SIZE.1 / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert!(!rt.state.drawer.is_open(), "the scrim closes it");
    assert!(
        rt.elements()
            .iter()
            .all(|e| e.key.as_deref() != Some("first"))
    );
}

#[test]
fn a_drag_past_halfway_opens_and_a_flick_back_closes() {
    let mut d = DrawerState::default();
    d.drag_to(0.3);
    d.drag_to(0.6);
    d.release();
    assert!(d.is_open());
    d.drag_to(0.7);
    d.drag_to(0.55);
    d.release();
    assert!(
        !d.is_open(),
        "a flick toward closed closes from past halfway"
    );
}

#[test]
fn the_trailing_drawer_sits_on_the_trailing_edge() {
    let mut s = DrawerHost {
        side: DrawerSide::Trailing,
        ..DrawerHost::default()
    };
    s.drawer.open();
    let rt = runtime(s, view);
    let r = crate::element(&rt, "sidebar-drawer").rect;
    assert!((r[0] + r[2] - crate::SIZE.0).abs() < 1.0, "{r:?}");
}
