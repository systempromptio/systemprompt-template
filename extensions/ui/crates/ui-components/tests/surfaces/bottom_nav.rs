use systemprompt_ui_components::bottom_nav::{BottomNav, NavItem};
use systemprompt_ui_components::theme::rune::{Cx, El, Key, col};

use crate::{element, field, focused, has, key, node, runtime, tokens};

#[derive(Default)]
struct State {
    selected: usize,
}

// Why: a phone's home indicator inset.
const SAFE_BOTTOM: f32 = 34.0;

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
    let k = &t.kit;
    let nav = BottomNav::new("nav", "Sections")
        .item(NavItem::new("chats", "Chats", k.glyph.chevron_down))
        .item(NavItem::new("drive", "Drive", k.glyph.chevron_down))
        .item(NavItem::new("settings", "Settings", k.glyph.chevron_down))
        .selected(s.selected)
        .safe_bottom(SAFE_BOTTOM)
        .build(t, |s: &mut State, i| s.selected = i);
    col().w_full().h_full().justify_end().child(nav)
}

#[test]
fn every_destination_is_a_tab_at_least_the_minimum_hit_target() {
    let rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "nav"), "role"), Some("tab-list"));
    assert_eq!(field(node(&tree, "nav"), "name"), Some("Sections"));
    let target = crate::tokens_static().layout.min_hit_target;
    for (i, item) in ["chats", "drive", "settings"].into_iter().enumerate() {
        let n = node(&tree, item);
        assert_eq!(field(n, "role"), Some("tab"), "{n:#}");
        assert_eq!(has(n, "selected"), i == 0, "{n:#}");
        let r = element(&rt, item).rect;
        assert!(r[2] >= target && r[3] >= target, "{item} is {r:?}");
    }
}

#[test]
fn the_bar_clears_the_bottom_safe_area() {
    let rt = runtime(State::default(), view);
    let bar = element(&rt, "nav").rect;
    let item = element(&rt, "chats").rect;
    let gap = (bar[1] + bar[3]) - (item[1] + item[3]);
    assert!(
        gap >= SAFE_BOTTOM,
        "the targets sit {gap} pt above the bar's bottom"
    );
}

#[test]
fn arrows_rove_and_return_selects() {
    let mut rt = runtime(State::default(), view);
    key(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("chats"));
    key(&mut rt, Key::Right);
    assert_eq!(focused(&rt).as_deref(), Some("drive"));
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.selected, 1);
}
