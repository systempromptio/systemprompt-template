//! The main area with no session open: the page's one large moment. A
//! greeting on the heading step of the type scale over a muted line that
//! names what to do next, above the centred composer the frame docks below
//! it. The line names the New session key only where there is a keyboard to
//! press it on: Regular and Wide.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Align, El, col, text};

use super::commands::command;
use super::{FrameCommand, FrameIntent, SizeClass, strings};

pub fn home(t: &Tokens, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let keys = if size.is_compact() {
        None
    } else {
        command(FrameIntent::NewSession.command_id()).and_then(FrameCommand::keybind_label)
    };
    let body = strings::home_body(keys.as_deref());
    col()
        .key("home")
        .role("group")
        .label(strings::NO_SESSION_OPEN)
        .description(body.clone())
        .w_full()
        .px(s.md)
        .gap(s.xs)
        .center()
        .child(
            text(strings::NO_SESSION_OPEN)
                .key("title")
                .font(t.headings.heading)
                .color(k.c.text_base)
                .align(Align::Center)
                .wrap()
                .a11y_hidden(),
        )
        .child(
            text(body)
                .key("description")
                .font(k.ty.ui)
                .color(k.c.text_muted)
                .align(Align::Center)
                .wrap()
                .a11y_hidden(),
        )
}
