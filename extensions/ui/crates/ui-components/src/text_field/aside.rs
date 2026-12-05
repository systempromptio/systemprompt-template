//! The help line under a labelled field: the hint in rune-kit's muted small
//! type, or, while the field is invalid, the error in its place, drawn in the
//! danger ink after the alert glyph at the small icon size; and the shell's
//! height, which a picker beside a field shares.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, LiveRegion, icon, row, text};
use systemprompt_ui_theme::rune_kit::Field;

use crate::glyphs::TRIANGLE_ALERT;

// Why: the shell's height, the field metrics' input height, so a picker
// beside a field (a select trigger) stands exactly as tall.
#[must_use]
pub fn height(t: &Tokens) -> f32 {
    t.kit
        .metrics
        .field
        .map_or(t.density.desktop.row, |m| m.height)
}

// Why: rune-kit's suffix is muted text alone, so an error is not handed to
// it: the line is appended after the control here and the group keeps the
// error as its description, as the suffix would have set it. A description
// alone is not a node a phone's reader lists, so the line is an alert of
// its own, labelled with the error and announced when it appears.
pub(super) fn field(
    t: &Tokens,
    label: &str,
    control: El,
    (hint, error): (Option<&String>, Option<&String>),
) -> El {
    let kit = &t.kit;
    let field = Field::new().label(label.to_owned()).control(control);
    let Some(error) = error else {
        let field = match hint {
            Some(hint) => field.suffix(hint.clone()),
            None => field,
        };
        return field.build(kit);
    };
    field
        .build(kit)
        .description(error.clone())
        .child(error_line(t, error.clone()))
}

fn error_line(t: &Tokens, error: String) -> El {
    let ink = t.kit.c.danger.fg;
    row()
        .key("suffix")
        .role("alert")
        .label(error.clone())
        .live_region(LiveRegion::Assertive)
        .w_full()
        .gap(t.layout.space.xxs)
        .items_start()
        .child(
            icon(&TRIANGLE_ALERT, t.icons.sm)
                .key("error-glyph")
                .color(ink)
                .a11y_hidden(),
        )
        .child(
            text(error)
                .key("error")
                .font(t.kit.ty.small)
                .color(ink)
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .a11y_hidden(),
        )
}
