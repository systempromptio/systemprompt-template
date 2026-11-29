use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};

use crate::{click, field, focus_order, has, node, runtime, tokens};

#[derive(Default)]
struct State {
    pressed: u32,
}

fn view(_: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
    col()
        .role("listbox")
        .label("Sessions")
        .child(
            ListRow::new("plain", "Plain")
                .on_press(|s: &mut State| s.pressed += 1)
                .build(t),
        )
        .child(ListRow::new("chosen", "Chosen").selected(true).build(t))
        .child(
            ListRow::new("off", "Unavailable")
                .disabled(true)
                .on_press(|s: &mut State| s.pressed += 10)
                .build(t),
        )
        .child(
            ListRow::new("full", "With detail")
                .subtitle("2 hours ago")
                .tall()
                .leading(text("L").key("lead"))
                .trailing(text("T").key("trail"))
                .build(t),
        )
}

#[test]
fn rows_are_named_options_with_their_states() {
    let rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    let plain = node(&tree, "plain");
    assert_eq!(field(plain, "role"), Some("list-box-option"), "{plain:#}");
    assert_eq!(field(plain, "name"), Some("Plain"));
    assert!(!has(plain, "selected"));
    assert!(has(node(&tree, "chosen"), "selected"));
    assert!(has(node(&tree, "off"), "disabled"));
    assert_eq!(
        field(node(&tree, "full"), "description"),
        Some("2 hours ago")
    );
}

#[test]
fn focus_follows_the_visual_order_and_skips_a_disabled_row() {
    let mut rt = runtime(State::default(), view);
    assert_eq!(
        focus_order(&mut rt, 3),
        ["plain", "chosen", "full"],
        "the disabled row is skipped"
    );
}

#[test]
fn a_press_acts_and_a_disabled_row_does_not() {
    let mut rt = runtime(State::default(), view);
    click(&mut rt, "plain");
    assert_eq!(rt.state.pressed, 1);
    click(&mut rt, "off");
    assert_eq!(rt.state.pressed, 1);
}
