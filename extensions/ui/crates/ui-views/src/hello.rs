//! One window with one text label, in Rune's own default theme.

use systemprompt_ui_components::theme::rune::tok::{self, type_};
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};

pub const TITLE: &str = "Enterprise Demo";
pub const GREETING: &str = "Hello from Enterprise Demo";
pub const GREETING_LABEL: &str = "Greeting";
pub const SIZE: (f32, f32) = (480.0, 240.0);

pub const SCENES: &[(&str, fn(&mut State))] = &[("hello", |_| {})];

/// The hello view's state: none yet.
#[derive(Debug, Default)]
pub struct State;

pub fn view(_: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let label = text(GREETING)
        .key("greeting")
        .label(GREETING_LABEL)
        .font(type_::TITLE)
        .color(t.text);
    col().w_full().h_full().center().fill(t.bg).child(label)
}
