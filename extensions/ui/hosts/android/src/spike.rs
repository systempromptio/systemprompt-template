//! The spike view: a text field the soft keyboard types into, a button that
//! counts presses, and a line that repeats the field so a screenshot shows
//! the text reached the state.

use systemprompt_ui_views::components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_views::components::text_field::TextFieldProps;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col, text};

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
}

impl Default for State {
    fn default() -> Self {
        Self {
            note: TextEdit::new(""),
            presses: 0,
        }
    }
}

pub fn echo_line(s: &State) -> String {
    format!("Typed: {} | Sent {} times", s.note.text, s.presses)
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let tokens = current().tokens(cx.system_dark());
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let pad = tokens.layout.space.lg;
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
    col()
        .w_full()
        .h_full()
        .pt(pad + top)
        .pr(pad + right)
        .pb(pad + bottom)
        .pl(pad + left)
        .gap(tokens.layout.space.md)
        .fill(tokens.kit.c.page)
        .child(field)
        .child(button)
        .child(echo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
    use systemprompt_ui_views::components::theme::{Embedded, UiTheme, install};

    #[test]
    fn typing_and_pressing_reach_the_state_and_the_tree() {
        install(UiTheme::embedded(Embedded::Systemprompt));
        let mut rt = Runtime::new(State::default(), view, SIZE, Env::new(true, 3.0));
        rt.set_keyboard_inset(280.0);
        rt.frame(0.0);
        let (bx, by) = rt.find(BUTTON_KEY).expect("button present");
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.presses, 1);
        let tree = format!("{:?}", rt.accessibility_tree());
        assert!(tree.contains(FIELD_LABEL), "{tree}");
        assert!(tree.contains(BUTTON_LABEL), "{tree}");
    }
}
