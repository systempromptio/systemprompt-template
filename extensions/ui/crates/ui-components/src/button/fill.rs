//! What a button kind draws: the kit variant it rides on, its label ink and
//! the fill that gives it a shape on any container: the secondary fill that
//! separates a control from an opaque ground, the subtle control fill that
//! replaces it over the window's material, and the danger fill white reads on.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{Color, El, text};
use systemprompt_ui_theme::rune_kit::{Button, ButtonVariant};

use super::ButtonKind;
use crate::contrast::{self, ratio};
use crate::feedback::Tone;

pub(super) const fn variant(kind: ButtonKind) -> ButtonVariant {
    match kind {
        ButtonKind::Primary => ButtonVariant::Submit,
        ButtonKind::Secondary | ButtonKind::Danger => ButtonVariant::Neutral,
        ButtonKind::Ghost => ButtonVariant::Ghost,
    }
}

// Why: the label ink a kind sets over the kit's: white on the danger fill.
pub(super) fn ink(t: &Tokens, kind: ButtonKind) -> Option<Color> {
    (kind == ButtonKind::Danger).then_some(t.kit.c.white)
}

// Why: rune-kit's button for `kind`, its label in the kind's own ink.
pub(crate) fn kit_button(t: &Tokens, kind: ButtonKind, label: String) -> Button {
    let button = Button::new(label.clone()).variant(variant(kind));
    match ink(t, kind) {
        Some(ink) => button.label_with(move |font, _| text(label).font(font).color(ink)),
        None => button,
    }
}

// Why: Gives a built kit button its kind's shape. rune-kit's neutral fill is
// the container's own colour and its outline ring is under 1.2 to 1, so a
// secondary button would read as bare text on a card or a dialog.
pub(crate) fn skin(t: &Tokens, kind: ButtonKind, el: El) -> El {
    let c = &t.kit.c;
    match kind {
        // Why: no kind draws a border, so a button turning from one kind to
        // another cross-fades fill and ink on one token and nothing appears.
        ButtonKind::Primary => el,
        ButtonKind::Secondary => el.fill(control_fill(t)),
        ButtonKind::Ghost => el.hover(c.pressed).focus_fill(c.hover),
        ButtonKind::Danger => el.fill(danger_fill(t)),
    }
}

// Why: The fill of a secondary button: the first raised layer that stands
// off both grounds a control sits on, the window (`page`) and a card
// (`layer_01`), since it has no outline to separate it.
#[must_use]
pub fn secondary_fill(t: &Tokens) -> Color {
    let c = &t.kit.c;
    let weakest = |fill: Color| ratio(fill, c.page).min(ratio(fill, c.layer_01));
    let candidates = [c.layer_02, c.layer_03, c.layer_04];
    candidates
        .into_iter()
        .find(|fill| weakest(*fill) >= SEPARATE)
        .or_else(|| {
            candidates
                .into_iter()
                .max_by(|a, b| weakest(*a).total_cmp(&weakest(*b)))
        })
        .unwrap_or(c.layer_02)
}

// Why: The fill white text sits on in a danger button, at AA: the theme's
// danger mark when white reads on it, else its danger text colour, else the
// mark deepened toward black (a theme with no dark danger fill, the dark
// scheme here; listed in the hand-off for the theme crate).
#[must_use]
pub fn danger_fill(t: &Tokens) -> Color {
    let c = &t.kit.c;
    let solid = Tone::Danger.colors(t).solid;
    let fill = contrast::first_reaching(&[solid, c.danger.fg], c.white, contrast::TEXT);
    contrast::deepen(fill, c.white, c.black, contrast::TEXT)
}

// Why: Fluent's subtle control fill over the material: the text colour at a
// few percent, so a secondary control darkens the glass in light and lifts
// it in dark and the texture shows through, never an opaque white box. On
// an opaque ground it is the secondary fill, which must stand off it alone.
#[must_use]
pub fn control_fill(t: &Tokens) -> Color {
    if crate::environment::get().material {
        t.kit.c.text_base.alpha(SUBTLE_FILL)
    } else {
        secondary_fill(t)
    }
}

// Why: the least luminance ratio at which two flat fills read as two
// surfaces side by side.
const SEPARATE: f32 = 1.1;

// Why: Fluent's subtle fill strength, a tint the material reads through.
const SUBTLE_FILL: f32 = 0.06;
