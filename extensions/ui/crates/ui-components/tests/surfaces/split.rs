use systemprompt_ui_components::pointer;
use systemprompt_ui_components::split::{PaneState, SplitPane};
use systemprompt_ui_components::theme::rune::{Cx, El, text};

use systemprompt_ui_components::theme::rune::Key;

use crate::{element, field, focused, key, node, runtime, scheme_tokens};

struct State {
    sidebar: PaneState,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    SplitPane::new("split", text("Transcript").key("main"))
        .sidebar(
            &s.sidebar,
            |s: &mut State| &mut s.sidebar,
            text("Sessions").key("side"),
        )
        .build(t)
}

#[test]
fn the_sidebar_sits_beside_the_main_pane_at_its_width() {
    let rt = runtime(
        State {
            sidebar: PaneState::new(240.0),
        },
        view,
    );
    let side = element(&rt, "side").rect;
    let main = element(&rt, "main").rect;
    assert!(side[0] < main[0], "the sidebar is left of the main pane");
    assert!(
        main[0] >= 240.0 - 1.0,
        "the main pane starts past the sidebar: {main:?}"
    );
}

#[test]
fn the_divider_is_a_separator_the_arrow_keys_resize() {
    let mut rt = runtime(
        State {
            sidebar: PaneState::new(240.0),
        },
        view,
    );
    let tree = rt.accessibility_json();
    let divider = node(&tree, "sidebar-divider");
    assert_eq!(field(divider, "role"), Some("splitter"), "{divider:#}");
    for _ in 0..4 {
        key(&mut rt, Key::Tab);
        if focused(&rt).as_deref() == Some("sidebar-divider") {
            break;
        }
    }
    assert_eq!(focused(&rt).as_deref(), Some("sidebar-divider"));
    let before = rt.state.sidebar.width();
    key(&mut rt, Key::Right);
    assert!(
        rt.state.sidebar.width() > before,
        "Right widens the sidebar"
    );
    key(&mut rt, Key::Left);
    assert!(
        (rt.state.sidebar.width() - before).abs() < 0.5,
        "Left narrows it back"
    );
}

#[test]
fn the_panes_are_inset_and_on_different_surfaces() {
    let rt = runtime(
        State {
            sidebar: PaneState::new(240.0),
        },
        view,
    );
    let side = element(&rt, "side").rect;
    let pane = element(&rt, "sidebar").rect;
    assert!(
        side[0] - pane[0] >= 8.0,
        "the title sits off the pane's edge"
    );
    assert_ne!(element(&rt, "sidebar").fill, element(&rt, "main-pane").fill);
}

#[test]
fn the_divider_shows_the_column_resize_shape() {
    let mut rt = runtime(
        State {
            sidebar: PaneState::new(240.0),
        },
        view,
    );
    let (x, y) = rt.find("sidebar-divider").expect("the divider is laid out");
    rt.pointer_move(x, y);
    assert_eq!(rt.cursor(), pointer::RESIZE_COLUMN);
}
