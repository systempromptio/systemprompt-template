//! The browser step: before the page opens, what will happen and why; while
//! it is open, a calm progress line in a polite live region and, for a
//! device flow, the code to enter with a copy action.

use super::strings::SignInWords as W;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextStyle, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::{self, TextRole};

use super::steps::{Step, StepCx, button, instance_head, words};
use super::{SignInIntent, strings};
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

fn code<S: 'static>(c: StepCx<'_, S>, code: &str) -> El {
    let (t, size, send) = (c.t, c.size, c.send);
    let s = &t.layout.space;
    let copy = IconButtonProps::new("copy-code", &glyphs::COPY, W::Copy.text(c.locale))
        .kind(IconButtonKind::Ghost)
        .view(t, move |state: &mut S| send(state, SignInIntent::CopyCode))
        .min_w(touch_height(t, size))
        .min_h(touch_height(t, size));
    col()
        .key("device-code")
        .role("group")
        .label(strings::fact(c.locale, W::Code.text(c.locale), code))
        .w_full()
        .gap(s.xs)
        .child(words(t, size, "code-body", W::CodeBody.text(c.locale)))
        .child(
            row()
                .w_full()
                .gap(s.sm)
                .center_y()
                .child(value(t, size, code).key("code-value").grow(1.0))
                .child(copy),
        )
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn browser<S: 'static>(
    c: StepCx<'_, S>,
    instance: &str,
    waiting: bool,
    code_value: Option<&str>,
) -> Step {
    let (t, size) = (c.t, c.size);
    let mut body = vec![instance_head(t, size, instance)];
    let mut actions = Vec::new();
    if waiting {
        body.push(
            col()
                .key("waiting")
                .role("status")
                .label(W::Waiting.text(c.locale))
                .live_region(LiveRegion::Polite)
                .w_full()
                .gap(t.layout.space.xs)
                .child(words(
                    t,
                    size,
                    "waiting-body",
                    W::WaitingBody.text(c.locale),
                ))
                .child(
                    ProgressBar::new("waiting-progress")
                        .label(W::Waiting.text(c.locale))
                        .build(t),
                ),
        );
        if let Some(value) = code_value {
            body.push(code(c, value));
        }
        actions.push(button(
            c,
            "open-browser",
            W::OpenBrowser.text(c.locale),
            ButtonKind::Secondary,
            SignInIntent::OpenBrowser,
        ));
    } else {
        body.push(words(
            t,
            size,
            "step-body",
            strings::say(c.locale, W::BrowserBody, "instance", instance),
        ));
        actions.push(button(
            c,
            "open-browser",
            W::OpenBrowser.text(c.locale),
            ButtonKind::Primary,
            SignInIntent::OpenBrowser,
        ));
    }
    // Why: while the browser has the sign-in, the way out is Cancel, which
    // drops the attempt's answer; Back only before it opens.
    let (key, label, intent) = if waiting {
        ("cancel", W::Cancel, SignInIntent::Cancel)
    } else {
        ("back", W::Back, SignInIntent::Back)
    };
    actions.push(button(
        c,
        key,
        label.text(c.locale),
        ButtonKind::Ghost,
        intent,
    ));
    Step {
        heading: if waiting {
            W::Waiting.text(c.locale)
        } else {
            W::Browser.text(c.locale)
        }
        .to_owned(),
        body,
        actions,
    }
}
