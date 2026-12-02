use systemprompt_ui_components::popover::Popover;
use systemprompt_ui_components::theme::rune::{Cx, El, Key, col, text};
use systemprompt_ui_components::theme::rune_kit::{Button, root};

use crate::{by_role, field, has_state, key, node, runtime, scheme_tokens};

#[derive(Default)]
struct State {
    open: bool,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let trigger = Button::new("Details")
        .on_press(|s: &mut State| s.open = !s.open)
        .build(&t.kit)
        .key("details");
    let mut layer = Vec::new();
    let popover = Popover::new("info", trigger)
        .title("Session details")
        .child(text("Started 2 hours ago").key("started"))
        .open(s.open)
        .on_close(|s: &mut State| s.open = false)
        .build(t, &mut layer);
    root(col().child(popover), layer)
}

#[test]
fn a_closed_popover_shows_a_collapsed_trigger() {
    let rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    assert!(by_role(&tree, "dialog").is_none());
    assert!(has_state(node(&tree, "details"), "collapsed"), "{tree:#}");
}

#[test]
fn an_open_popover_is_a_named_surface_that_closes_on_an_outside_press() {
    let mut rt = runtime(State::default(), view);
    key(&mut rt, Key::Tab);
    key(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.open, "Space opens it from the trigger");
    let tree = rt.accessibility_json();
    assert!(has_state(node(&tree, "details"), "expanded"));
    let surface = by_role(&tree, "dialog").expect("the popover surface");
    assert_eq!(
        field(surface, "name"),
        Some("Session details"),
        "{surface:#}"
    );
    assert_eq!(field(node(&tree, "close"), "role"), Some("button"));
    let (w, h) = crate::SIZE;
    rt.pointer_down(w - 1.0, h - 1.0);
    rt.pointer_up(w - 1.0, h - 1.0);
    crate::settle(&mut rt);
    assert!(!rt.state.open, "a press outside closes it");
}

#[test]
fn its_close_button_closes_it() {
    let mut rt = runtime(State { open: true }, view);
    crate::click(&mut rt, "close");
    assert!(!rt.state.open);
}
