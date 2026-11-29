use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::theme::rune::{Cx, El};
use systemprompt_ui_components::theme::rune_kit::Button;

use crate::{field, focus_order, node, runtime, tokens};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let t = tokens(cx);
    EmptyState::new("empty", "No sessions yet")
        .icon(t.kit.glyph.search)
        .description("Start one from the composer.")
        .action(Button::new("New session").build(&t.kit).key("new"))
        .build(t)
}

#[test]
fn an_empty_state_is_a_named_group_with_its_action_focusable() {
    let mut rt = runtime((), view);
    let tree = rt.accessibility_json();
    let empty = node(&tree, "empty");
    assert_eq!(field(empty, "role"), Some("group"), "{empty:#}");
    assert_eq!(field(empty, "name"), Some("No sessions yet"));
    assert_eq!(
        field(empty, "description"),
        Some("Start one from the composer.")
    );
    assert_eq!(focus_order(&mut rt, 1), ["new"]);
}
