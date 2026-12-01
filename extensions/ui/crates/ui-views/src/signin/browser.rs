//! The browser step: before the page opens, what will happen and why; while
//! it is open, a calm progress line in a polite live region and, for a
//! device flow, the code to enter with a copy action.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextStyle, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::{self, TextRole};

use super::steps::{Step, StepCx, button, instance_head, words};
use super::{Dispatch, SignInIntent, strings};
use crate::governance::touch_height;

// Why: on a desktop the code is the step's one figure, set large in the
// mono face so each character reads apart (0 from O, 1 from l) as it is
// typed elsewhere; a phone keeps its figure style.
fn value(t: &Tokens, size: SizeClass, code: &str) -> El {
    if size.is_compact() {
        return typography::figure(t, size, code.to_owned());
    }
    let title = t.headings.title;
    typography::mono(t, size, code.to_owned()).font(TextStyle {
        size: title.size,
        line_height: title.line_height,
        ..TextRole::Mono.style(t, size)
    })
}

fn code<S: 'static>(t: &Tokens, code: &str, size: SizeClass, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
    let copy = IconButtonProps::new("copy-code", &glyphs::COPY, strings::COPY)
        .kind(IconButtonKind::Ghost)
        .view(t, move |state: &mut S| send(state, SignInIntent::CopyCode))
        .min_w(touch_height(t, size))
        .min_h(touch_height(t, size));
    col()
        .key("device-code")
        .role("group")
        .label(format!("{}: {code}", strings::CODE))
        .w_full()
        .gap(s.xs)
        .child(words(t, size, "code-body", strings::CODE_BODY))
        .child(
            row()
                .w_full()
                .gap(s.sm)
                .center_y()
                .child(value(t, size, code).key("code-value").grow(1.0))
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
    let mut body = vec![instance_head(t, size, instance)];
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
                .child(words(t, size, "waiting-body", strings::WAITING_BODY))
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
        body.push(words(t, size, "step-body", strings::browser_body(instance)));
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
