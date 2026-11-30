//! The spike view: a list row that opens a detail page (`detail`), then a
//! text field the soft keyboard types into, a button that counts presses, and
//! a line that repeats the field so a screenshot shows the text reached the
//! state. The field, the button and the line sit at the bottom of the screen,
//! as a composer does, and the bottom padding is the larger of the safe area
//! and the keyboard inset, so the keyboard pushes them up rather than covering
//! them.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::current;
use systemprompt_ui_components::theme::rune::{Cx, El, TextEdit, col, spacer, text};

use crate::detail::{self, Detail};
use crate::motion;

pub const TITLE: &str = "Enterprise Demo";
pub const SIZE: (f32, f32) = (360.0, 800.0);
pub const FIELD_KEY: &str = "note";
pub const FIELD_LABEL: &str = "Note";
pub const BUTTON_KEY: &str = "send";
pub const BUTTON_LABEL: &str = "Send";
pub const ECHO_KEY: &str = "echo";

#[derive(Debug)]
pub struct State {
    pub note: TextEdit,
    pub presses: u32,
    pub detail: Detail,
    pub reduced_motion: Option<bool>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            note: TextEdit::new(""),
            presses: 0,
            detail: Detail::default(),
            reduced_motion: None,
        }
    }
}

pub fn echo_line(s: &State) -> String {
    format!("Typed: {} | Sent {} times", s.note.text, s.presses)
}

const fn detail_of(s: &mut State) -> &mut Detail {
    &mut s.detail
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    motion::follow_host(cx, s.reduced_motion);
    let tokens = current().tokens(cx.system_dark());
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let pad = tokens.layout.space.lg;
    let root = col()
        .w_full()
        .h_full()
        .pt(pad + top)
        .pr(pad + right)
        .pb(pad + bottom)
        .pl(pad + left)
        .gap(tokens.layout.space.md)
        .fill(tokens.kit.c.page);
    if s.detail.open {
        let page = detail::page(tokens, &s.detail, detail_of);
        return detail::back_swipe(tokens, root, detail_of).child(page);
    }
    let field = TextFieldProps::new(FIELD_KEY, FIELD_LABEL)
        .placeholder("Type a note")
        .view(tokens, &s.note, |s: &mut State| &mut s.note);
    let button = ButtonProps::new(BUTTON_KEY, BUTTON_LABEL)
        .kind(ButtonKind::Primary)
        .view(tokens, |s: &mut State| s.presses += 1);
    let echo = text(echo_line(s))
        .key(ECHO_KEY)
        .font(tokens.kit.ty.ui)
        .color(tokens.kit.c.text_base);
    root.child(detail::row(tokens, detail_of))
        .child(spacer())
        .child(field)
        .child(button)
        .child(echo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use systemprompt_ui_components::theme::rune::{Env, Runtime, TouchPhase};
    use systemprompt_ui_components::theme::{Embedded, UiTheme, install};

    const KEYBOARD: f32 = 280.0;

    fn runtime() -> Runtime<State> {
        install(UiTheme::embedded(Embedded::Systemprompt));
        Runtime::new(State::default(), view, SIZE, Env::new(true, 3.0))
    }

    fn tap(rt: &mut Runtime<State>, key: &str) {
        let (x, y) = rt.find(key).expect("element present");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }

    #[test]
    fn typing_and_pressing_reach_the_state_and_the_tree() {
        let mut rt = runtime();
        rt.set_keyboard_inset(KEYBOARD);
        rt.frame(0.0);
        tap(&mut rt, BUTTON_KEY);
        assert_eq!(rt.state.presses, 1);
        let tree = format!("{:?}", rt.accessibility_tree());
        assert!(tree.contains(FIELD_LABEL), "{tree}");
        assert!(tree.contains(BUTTON_LABEL), "{tree}");
        assert!(tree.contains(detail::ROW_TITLE), "{tree}");
    }

    #[test]
    fn the_keyboard_pushes_the_field_and_the_button_above_it() {
        let mut rt = runtime();
        rt.frame(0.0);
        let (_, resting) = rt.find(BUTTON_KEY).expect("button present");
        assert!(
            resting > SIZE.1 - KEYBOARD,
            "the button rests at the bottom: {resting}"
        );
        rt.set_keyboard_inset(KEYBOARD);
        for _ in 0..90 {
            rt.frame(1.0 / 60.0);
        }
        let keyboard_top = SIZE.1 - KEYBOARD;
        for key in [FIELD_KEY, BUTTON_KEY, ECHO_KEY] {
            let ([_, y, _, h], _) = rt.presented(key).expect("element presented");
            assert!(
                y + h <= keyboard_top,
                "{key} ends at {} under the keyboard top {keyboard_top}",
                y + h
            );
        }
    }

    #[test]
    fn the_row_opens_the_detail_and_an_edge_drag_flies_it_home() {
        let mut rt = runtime();
        rt.frame(0.0);
        tap(&mut rt, detail::ROW_KEY);
        assert!(rt.state.detail.open);
        for _ in 0..60 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.find(detail::CARD_KEY).is_some());
        let y = 400.0;
        rt.touch(1, TouchPhase::Started, 4.0, y, 0.0);
        for step in 1..=10 {
            let x = 4.0 + 25.0 * step as f32;
            rt.touch(1, TouchPhase::Moved, x, y, 0.016 * f64::from(step));
            rt.frame(0.016);
        }
        assert!(
            rt.state.detail.drag > 200.0,
            "the page follows the finger: {}",
            rt.state.detail.drag
        );
        rt.touch(1, TouchPhase::Ended, 254.0, y, 0.2);
        rt.frame(1.0 / 60.0);
        assert!(!rt.state.detail.open);
        assert_eq!(rt.state.detail.closes, 1);
        let flew = rt.matched_handovers();
        assert!(
            !flew.is_empty(),
            "the card's matched flight starts on release"
        );
        assert!(rt.find(detail::ROW_KEY).is_some());
    }
}
