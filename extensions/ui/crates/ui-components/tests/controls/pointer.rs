use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::icon_button::IconButtonProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{Cursor, Cx, El, TextEdit, col};
use systemprompt_ui_components::{glyphs, pointer};

use super::harness::{Harness, tokens};

#[derive(Default)]
struct State {
    edit: TextEdit,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
    col()
        .gap(t.layout.space.sm)
        .child(ButtonProps::new("save", "Save").view(t, |_: &mut State| {}))
        .child(
            ButtonProps::new("off", "Delete")
                .disabled(true)
                .view(t, |_: &mut State| {}),
        )
        .child(IconButtonProps::new("new", &glyphs::GEAR, "Settings").view(t, |_: &mut State| {}))
        .child(
            TextFieldProps::new("name", "Display name")
                .view(t, &s.edit, |s: &mut State| &mut s.edit),
        )
        .child(
            TextFieldProps::new("org", "Organisation")
                .disabled(true)
                .view(t, &s.edit, |s: &mut State| &mut s.edit),
        )
}

fn at(h: &mut Harness<State>, key: &str) -> Cursor {
    h.hover(key);
    h.rt.cursor()
}

#[test]
fn pressable_controls_keep_the_arrow() {
    let mut h = Harness::new(State::default(), view, false);
    assert_eq!(at(&mut h, "save"), pointer::PRESS);
    assert_eq!(at(&mut h, "new"), pointer::PRESS);
    assert_eq!(pointer::PRESS, Cursor::Default);
}

#[test]
fn a_disabled_control_keeps_the_arrow() {
    let mut h = Harness::new(State::default(), view, false);
    assert_eq!(at(&mut h, "off"), Cursor::Default);
    assert_eq!(at(&mut h, "org-input"), Cursor::Default);
}

#[test]
fn a_text_field_shows_the_i_beam() {
    let mut h = Harness::new(State::default(), view, false);
    assert_eq!(at(&mut h, "name-input"), pointer::TEXT);
}
