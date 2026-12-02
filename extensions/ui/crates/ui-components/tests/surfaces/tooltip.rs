use systemprompt_ui_components::theme::rune::{Cx, El, col};
use systemprompt_ui_components::theme::rune_kit::{Button, root};
use systemprompt_ui_components::tooltip::Tooltip;

use crate::{by_role, field, node, runtime, scheme_tokens};

#[derive(Default)]
struct State {
    open: bool,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let trigger = Button::new("Save").build(&t.kit).key("save");
    let mut layer = Vec::new();
    let tip = Tooltip::new("save-tip", trigger, "Save the session (Ctrl+S)")
        .open(s.open)
        .build(t, &mut layer);
    root(col().child(tip), layer)
}

#[test]
fn a_hidden_tooltip_is_not_in_the_tree() {
    let rt = runtime(State::default(), view);
    assert!(by_role(&rt.accessibility_json(), "tooltip").is_none());
}

#[test]
fn a_shown_tooltip_is_named_and_describes_its_trigger() {
    let rt = runtime(State { open: true }, view);
    let tree = rt.accessibility_json();
    let tip = by_role(&tree, "tooltip").expect("the tooltip");
    assert_eq!(
        field(tip, "name"),
        Some("Save the session (Ctrl+S)"),
        "{tip:#}"
    );
    assert_eq!(
        field(node(&tree, "save"), "description"),
        Some("Save the session (Ctrl+S)")
    );
}
