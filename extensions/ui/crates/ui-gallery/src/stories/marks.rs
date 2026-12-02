//! The kit's single marks: the spinner, a busy button and the brand mark.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::indicators::{Spinner, SpinnerSize};
use systemprompt_ui_components::surface::{MARK_SIZES, brand_mark};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use crate::story::{Story, ignore, page};

fn spinners(t: &Tokens, reduced: bool) -> El {
    let mut line = row().key("spinners").gap(t.layout.space.lg).center_y();
    for (i, size) in [SpinnerSize::Small, SpinnerSize::Medium, SpinnerSize::Large]
        .into_iter()
        .enumerate()
    {
        line = line.child(
            Spinner::new()
                .label("Loading")
                .size(size)
                .reduced_motion(reduced)
                .build(t)
                .key(format!("spinner-{i}")),
        );
    }
    page(t, line)
}

fn busy(t: &Tokens) -> El {
    let s = &t.layout.space;
    let pair = |key: &str, busy: bool, glyph: bool| {
        let mut props = ButtonProps::new(key.to_owned(), "Approve")
            .kind(ButtonKind::Primary)
            .busy(busy);
        if glyph {
            props = props.glyph(t.kit.glyph.check);
        }
        props.view(t, ignore)
    };
    page(
        t,
        col()
            .gap(s.md)
            .child(
                row()
                    .gap(s.md)
                    .child(pair("idle", false, true))
                    .child(pair("busy", true, true)),
            )
            .child(
                row()
                    .gap(s.md)
                    .child(pair("idle-plain", false, false))
                    .child(pair("busy-plain", true, false)),
            ),
    )
}

fn marks(t: &Tokens) -> El {
    let mut line = row().key("marks").gap(t.layout.space.lg).center_y();
    for side in MARK_SIZES {
        line = line.child(brand_mark(t, format!("mark-{side}"), side));
    }
    page(t, line)
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "spinner/sizes",
        "Spinner, sizes",
        "spinner-1",
        "The arc spinner at its three sizes.",
        |t, _| spinners(t, false)
    ),
    story!(
        "spinner/reduced",
        "Spinner, reduced motion",
        "spinner-1",
        "Under reduced motion the spinner is three still dots.",
        |t, _| spinners(t, true)
    ),
    story!(
        "button/busy-width",
        "Button, busy",
        "busy",
        "A busy button beside its idle twin: the spinner takes the glyph's slot, or lies over the label, and the width does not move.",
        |t, _| busy(t)
    ),
    story!(
        "brand-mark/sizes",
        "Brand mark",
        "marks",
        "The product's mark, traced from the brand icon, at 16, 20, 24, 32 and 48.",
        |t, _| marks(t)
    ),
];
