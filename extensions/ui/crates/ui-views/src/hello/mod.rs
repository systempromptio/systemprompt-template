//! One window with one text label, drawn with the installed theme in the
//! scheme the system asks for.

#[cfg(test)]
mod locale_tests;
mod strings;

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::current;
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};
use systemprompt_ui_components::typography::TextRole;

use strings::HelloWords;

pub const TITLE: &str = "Enterprise Demo";
pub const GREETING: &str = strings::english(HelloWords::Greeting);
pub const GREETING_LABEL: &str = strings::english(HelloWords::GreetingLabel);
pub const SIZE: (f32, f32) = (480.0, 240.0);

/// A named starting state for the headless tour.
pub type Scene = (&'static str, fn(&mut State));

pub const SCENES: &[Scene] = &[("hello", |_| {})];

/// The hello view's state: the language it greets in.
#[derive(Debug, Default, Clone, Copy)]
pub struct State {
    pub locale: Locale,
}

// Why: the unit tests hand `view` to a runtime as a function pointer, which
// quiets the lint there.
#[cfg_attr(
    not(test),
    expect(clippy::needless_pass_by_ref_mut, reason = "a Rune view signature")
)]
pub fn view(state: &State, cx: &mut Cx<State>) -> El {
    let tokens = current().tokens(cx.system_dark());
    let label = text(HelloWords::Greeting.text(state.locale))
        .key("greeting")
        .label(HelloWords::GreetingLabel.text(state.locale))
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
