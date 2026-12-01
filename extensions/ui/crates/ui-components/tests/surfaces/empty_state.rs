use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{element, field, node, runtime, scheme_tokens};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col().child(EmptyState::new("empty", "No sessions yet").build(t))
}

#[test]
fn an_empty_state_is_one_muted_line_and_nothing_else() {
    let rt = runtime((), view);
    let tree = rt.accessibility_json();
    let empty = node(&tree, "empty");
    assert_eq!(field(empty, "name"), Some("No sessions yet"), "{empty:#}");
    let t = crate::tokens_static();
    let line = element(&rt, "empty");
    assert_eq!(line.text_color, Some(t.kit.c.text_muted));
    assert!(
        line.rect[3] < t.layout.row_tall,
        "one line, not a block: {:?}",
        line.rect
    );
}
