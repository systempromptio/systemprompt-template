//! A failed sign-in step: the failure said quietly under the step's heading,
//! with the way on as the step's actions.

use super::strings::SignInWords as W;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::ConnectionStrip;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, LiveRegion, col, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::{glyphs as marks, typography};

use super::steps::{Step, StepCx, button};
use super::{SignInIntent, SignInProblem, strings};

// Why: a failure keeps the step's heading and says itself quietly: a muted
// mark, its title, then the cause and the next step in meta text, no toned
// box, since the step's own actions below are the way on. No connection is
// the one connection strip, since the gate has no frame to draw it.
pub(super) fn problem<S: 'static>(c: StepCx<'_, S>, problem: &SignInProblem) -> Step {
    let (t, size) = (c.t, c.size);
    let (title, cause, next) = strings::problem(c.locale, problem);
    let incompatible = *problem == SignInProblem::Incompatible;
    let body = if *problem == SignInProblem::Offline {
        ConnectionStrip::new(strings::cause_and_next(c.locale, &cause, next))
            .size_class(size)
            .build(t)
    } else {
        let glyph = if incompatible {
            &marks::UPDATE
        } else {
            &glyphs::CIRCLE_X
        };
        quiet_notice(
            t,
            size,
            glyph,
            title,
            &strings::cause_and_next(c.locale, &cause, next),
        )
    };
    // Why: trying again cannot cure a version the instance refuses, so an
    // incompatible instance leads with another instance and only offers a
    // second look; every other failure leads with trying again.
    let actions = if *problem == SignInProblem::AccountsUnavailable {
        vec![button(
            c,
            "retry",
            W::Retry.text(c.locale),
            ButtonKind::Primary,
            SignInIntent::Retry,
        )]
    } else if incompatible {
        vec![
            button(
                c,
                "other-instance",
                W::Other.text(c.locale),
                ButtonKind::Primary,
                SignInIntent::Back,
            ),
            button(
                c,
                "retry",
                W::CheckAgain.text(c.locale),
                ButtonKind::Secondary,
                SignInIntent::Retry,
            ),
        ]
    } else {
        vec![
            button(
                c,
                "retry",
                W::Retry.text(c.locale),
                ButtonKind::Primary,
                SignInIntent::Retry,
            ),
            button(
                c,
                "other-instance",
                W::Other.text(c.locale),
                ButtonKind::Ghost,
                SignInIntent::Back,
            ),
        ]
    };
    Step {
        heading: W::Flow.text(c.locale).to_owned(),
        body: vec![body],
        actions,
    }
}

fn quiet_notice(t: &Tokens, size: SizeClass, glyph: &'static Icon, title: &str, said: &str) -> El {
    let s = &t.layout.space;
    row()
        .key("problem")
        .role("alert")
        .label(title.to_owned())
        .description(said.to_owned())
        .live_region(LiveRegion::Assertive)
        .w_full()
        .gap(s.sm)
        .child(
            icon(glyph, t.icons.sm)
                .color(t.kit.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(s.xxs)
                .child(
                    typography::body(t, size, title.to_owned())
                        .key("title")
                        .wrap()
                        .w_full()
                        .a11y_hidden(),
                )
                .child(
                    typography::meta(t, size, said.to_owned())
                        .key("said")
                        .wrap()
                        .w_full()
                        .a11y_hidden(),
                ),
        )
}
