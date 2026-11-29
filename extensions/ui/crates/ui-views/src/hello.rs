//! One window with one text label, in Rune's own default theme.

use systemprompt_ui_components::theme::rune::tok::{self, type_};
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};

/// The window title and the label the hello view shows.
pub const TITLE: &str = "Enterprise Demo";
/// The text of the hello label.
pub const GREETING: &str = "Hello from Enterprise Demo";
/// The accessibility label of the hello text.
pub const GREETING_LABEL: &str = "Greeting";
/// The window size in points.
pub const SIZE: (f32, f32) = (480.0, 240.0);

/// Named states for headless captures (`--scene`), as listed in
/// extensions/ui/tour-states.txt. `hello` is the initial state.
pub const SCENES: &[(&str, fn(&mut State))] = &[("hello", |_| {})];

/// The hello view's state: none yet.
#[derive(Debug, Default)]
pub struct State;

/// The hello view: a centred title-size label.
pub fn view(_: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let label = text(GREETING)
        .key("greeting")
        .label(GREETING_LABEL)
        .font(type_::TITLE)
        .color(t.text);
    col().w_full().h_full().center().fill(t.bg).child(label)
}
