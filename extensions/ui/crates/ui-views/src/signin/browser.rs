//! The browser step: before the page opens, what will happen and why; while
//! it is open, a calm progress line in a polite live region and, for a
//! device flow, the code to enter with a copy action.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};

use super::steps::{Step, StepCx, button, words};
use super::{Dispatch, SignInIntent, strings};
use crate::governance::touch_height;

fn code<S: 'static>(t: &Tokens, code: &str, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let copy = ButtonProps::new("copy-code", strings::COPY)
        .kind(ButtonKind::Secondary)
        .view(t, move |state: &mut S| send(state, SignInIntent::CopyCode))
        .min_h(touch_height(t, size));
    col()
        .key("device-code")
        .role("group")
        .label(format!("{}: {code}", strings::CODE))
        .w_full()
        .gap(s.xs)
        .child(words(t, "code-body", strings::CODE_BODY))
        .child(
            row()
                .w_full()
                .gap(s.sm)
                .center_y()
                .child(
                    text(code.to_owned())
                        .key("code-value")
                        .font(t.headings.title)
                        .color(k.c.text_base)
                        .grow(1.0),
                )
                .child(copy),
        )
}

pub(super) fn browser<S: 'static>(
    c: StepCx<'_, S>,
    instance: &str,
    waiting: bool,
    code_value: Option<&str>,
) -> Step {
    let (t, size, send) = (c.t, c.size, c.send);
    let mut body = Vec::new();
    let mut actions = Vec::new();
    if waiting {
        body.push(
            col()
                .key("waiting")
                .role("status")
                .label(strings::WAITING)
                .live_region(LiveRegion::Polite)
                .w_full()
                .gap(t.layout.space.xs)
                .child(words(t, "waiting-body", strings::WAITING_BODY))
                .child(
                    ProgressBar::new("waiting-progress")
                        .label(strings::WAITING)
                        .build(t),
                ),
        );
        if let Some(value) = code_value {
            body.push(code(t, value, size, send));
        }
        actions.push(button(
            c,
            "open-browser",
            strings::OPEN_BROWSER,
            ButtonKind::Secondary,
            SignInIntent::OpenBrowser,
        ));
    } else {
        body.push(words(t, "step-body", strings::browser_body(instance)));
        actions.push(button(
            c,
            "open-browser",
            strings::OPEN_BROWSER,
            ButtonKind::Primary,
            SignInIntent::OpenBrowser,
        ));
    }
    actions.push(button(
        c,
        "back",
        strings::BACK,
        ButtonKind::Ghost,
        SignInIntent::Back,
    ));
    Step {
        heading: if waiting {
            strings::WAITING
        } else {
            strings::BROWSER
        }
        .to_owned(),
        body,
        actions,
    }
}
