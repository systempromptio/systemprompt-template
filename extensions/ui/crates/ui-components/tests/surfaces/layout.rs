use systemprompt_ui_components::layout::{Divider, SectionHeader};
use systemprompt_ui_components::theme::rune::{Cx, El, col, row};
use systemprompt_ui_components::theme::rune_kit::Button;

use crate::{by_role, element, field, focus_order, runtime, scheme_tokens};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col()
        .child(
            SectionHeader::new("today", "Today")
                .count(3)
                .trailing(Button::new("Clear").build(&t.kit).key("clear"))
                .build(t),
        )
        .child(Divider::horizontal().build(t).key("rule"))
        .child(Divider::horizontal().label("Older").build(t).key("older"))
        .child(
            row()
                .h(t.layout.row_tall)
                .child(Divider::vertical().build(t).key("bar")),
        )
}

#[test]
fn a_section_header_is_a_heading_with_its_action_after_it() {
    let mut rt = runtime((), view);
    let tree = rt.accessibility_json();
    let heading = by_role(&tree, "heading").expect("a heading");
    assert_eq!(field(heading, "name"), Some("Today"), "{heading:#}");
    assert_eq!(
        heading.get("level").and_then(serde_json::Value::as_u64),
        Some(2)
    );
    assert_eq!(focus_order(&mut rt, 1), ["clear"]);
}

#[test]
fn a_section_header_sits_on_the_content_leading_edge() {
    let rt = runtime((), view);
    let title = element(&rt, "title").rect[0];
    let body = element(&rt, "rule").rect[0];
    assert!(
        (title - body).abs() < 0.5,
        "heading at {title}, body at {body}"
    );
}

#[test]
fn dividers_are_separators_and_a_labelled_one_is_named() {
    // Why: Rune leaves a static separator out of the accessibility tree, so
    // the element list carries the proof.
    let rt = runtime((), view);
    assert_eq!(element(&rt, "rule").role, "separator");
    assert_eq!(element(&rt, "bar").role, "separator");
    let older = element(&rt, "older");
    assert_eq!(older.role, "separator");
    assert_eq!(older.label.as_deref(), Some("Older"));
    assert!(!older.focusable);
}
