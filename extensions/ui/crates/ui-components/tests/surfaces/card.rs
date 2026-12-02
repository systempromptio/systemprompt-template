use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};
use systemprompt_ui_components::theme::rune_kit::Button;

use crate::{field, focus_order, node, runtime, scheme_tokens};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    let first = Button::new("Open").build(&t.kit).key("open");
    let second = Button::new("Share").build(&t.kit).key("share");
    col().child(
        Card::new("usage")
            .title("Usage", None)
            .description("Tokens this week")
            .tone(Tone::Accent)
            .child(text("1,024").key("figure"))
            .action(first)
            .action(second)
            .build(t),
    )
}

#[test]
fn a_card_is_a_named_group_whose_actions_follow_in_order() {
    let mut rt = runtime((), view);
    let tree = rt.accessibility_json();
    let card = node(&tree, "usage");
    assert_eq!(field(card, "role"), Some("group"), "{card:#}");
    assert_eq!(field(card, "name"), Some("Usage"));
    assert_eq!(focus_order(&mut rt, 2), ["open", "share"]);
}
