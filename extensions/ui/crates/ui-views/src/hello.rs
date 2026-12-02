//! One window with one text label, drawn with the installed theme in the
//! scheme the system asks for.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::current;
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};
use systemprompt_ui_components::typography::TextRole;

pub const TITLE: &str = "Enterprise Demo";
pub const GREETING: &str = "Hello from Enterprise Demo";
pub const GREETING_LABEL: &str = "Greeting";
pub const SIZE: (f32, f32) = (480.0, 240.0);

/// A named starting state for the headless tour.
pub type Scene = (&'static str, fn(&mut State));

pub const SCENES: &[Scene] = &[("hello", |_| {})];

/// The hello view's state: none yet.
#[derive(Debug, Default, Clone, Copy)]
pub struct State;

#[expect(clippy::needless_pass_by_ref_mut, reason = "a Rune view signature")]
pub fn view(_: &State, cx: &mut Cx<State>) -> El {
    let tokens = current().tokens(cx.system_dark());
    let label = text(GREETING)
        .key("greeting")
        .label(GREETING_LABEL)
        // Why: a page title is set at its own size in every size class, so the
        // window's class does not change it.
        .font(TextRole::PageTitle.style(tokens, SizeClass::Regular))
        .color(tokens.kit.c.text_base);
    col()
        .w_full()
        .h_full()
        .center()
        .fill(tokens.kit.c.page)
        .child(label)
}
