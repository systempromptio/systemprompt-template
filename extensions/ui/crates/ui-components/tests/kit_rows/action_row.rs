use systemprompt_ui_components::action_sheet::{ActionRow, rows};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{click, element, inside, runtime, scheme_tokens, scheme_tokens_static};

#[derive(Default)]
struct State {
    pressed: Vec<&'static str>,
}

fn view(_: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let commands = [
        ActionRow::new("rename", "Rename")
            .glyph(&glyphs::PENCIL)
            .on_press(|s: &mut State| s.pressed.push("rename")),
        ActionRow::new("pause", "Pause").glyph(&glyphs::PAUSE),
        ActionRow::new(
            "delete",
            "Delete a conversation whose name runs past the row",
        )
        .glyph(&glyphs::TRASH)
        .danger(true)
        .on_press(|s: &mut State| s.pressed.push("delete")),
    ];
    col().key("sheet").w_full().children(rows(t, commands))
}

#[test]
fn every_command_is_a_touch_height_row_and_the_destructive_one_stands_apart() {
    let mut rt = runtime(State::default(), view);
    let t = scheme_tokens_static();
    let target = SizeClass::Compact.hit_target(t);
    for key in ["rename", "pause", "delete"] {
        let rect = element(&rt, key).rect;
        assert!(rect[3] >= target, "{key} is {} tall", rect[3]);
    }
    inside(&rt, "sheet", &["rename", "pause", "delete"]);
    let rule = element(&rt, "delete-rule").rect;
    assert!(element(&rt, "pause").rect[1] < rule[1] && rule[1] < element(&rt, "delete").rect[1]);
    assert_eq!(element(&rt, "rename").role, "button");
    assert_eq!(
        element(&rt, "pause").role,
        "text",
        "a muted command takes no press"
    );
    click(&mut rt, "pause");
    click(&mut rt, "rename");
    click(&mut rt, "delete");
    assert_eq!(rt.state.pressed, ["rename", "delete"]);
}

#[test]
fn a_destructive_command_alone_has_no_rule_above_it() {
    let t = scheme_tokens_static();
    let only = [ActionRow::new("delete", "Delete")
        .danger(true)
        .on_press(|_: &mut State| {})];
    assert_eq!(rows(t, only).len(), 1);
}
