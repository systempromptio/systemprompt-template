//! What a button kind draws: the kit variant it rides on, its label ink and
//! the fill that gives it a shape on any container: the secondary fill that
//! separates a control from an opaque ground (the same on content and on
//! chrome over the material) and the danger fill white reads on.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{Color, El, text};
use systemprompt_ui_theme::rune_kit::{Button, ButtonVariant, State};

use super::ButtonKind;
use crate::contrast::{self, ratio};
use crate::feedback::Tone;

pub(super) const fn variant(kind: ButtonKind) -> ButtonVariant {
    match kind {
        ButtonKind::Primary => ButtonVariant::Submit,
        ButtonKind::Secondary | ButtonKind::Danger => ButtonVariant::Neutral,
        ButtonKind::Ghost | ButtonKind::DangerQuiet => ButtonVariant::Ghost,
    }
}

// Why: the label ink a kind sets over the kit's: white on the danger fill,
// the danger text colour on the quiet destructive kind's bare ground.
pub(super) fn ink(t: &Tokens, kind: ButtonKind) -> Option<Color> {
    match kind {
        ButtonKind::Danger => Some(t.kit.c.white),
        ButtonKind::DangerQuiet => Some(danger_ink(t)),
        ButtonKind::Primary | ButtonKind::Secondary | ButtonKind::Ghost => None,
    }
}

// Why: the quiet destructive kind's words: the danger tone's text colour,
// which reaches the text contrast on the page and on a card.
#[must_use]
pub fn danger_ink(t: &Tokens) -> Color {
    Tone::Danger.colors(t).fg
}

// Why: the ghost ladder's overlay `step` (the kit's hover or pressed
// overlay) at its own strength, in the danger tone instead of the neutral
// ink, so a quiet destructive button warms toward red as it is pressed.
fn danger_step(t: &Tokens, step: Color) -> Color {
    t.kit.alpha(Tone::Danger.colors(t).solid, step.a)
}

// Why: the quiet destructive kind's hover and press overlays: the ghost
// kind's ladder (hover on the pressed overlay, press one hover step past
// it) in the danger tone.
fn danger_quiet_steps(t: &Tokens) -> (Color, Color) {
    let c = &t.kit.c;
    let hover = danger_step(t, c.pressed);
    let press = t
        .kit
        .alpha(Tone::Danger.colors(t).solid, c.pressed.a + c.hover.a);
    (hover, press)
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
        ButtonKind::DangerQuiet => {
            let (hover, press) = danger_quiet_steps(t);
            el.hover(hover)
                .press(press)
                .focus_fill(danger_step(t, c.hover))
        },
    }
}

// Why: a story's forced hover or press on a kind whose fill `skin` set:
// the kit composed its overlay on the neutral fill `skin` replaced, so the
// step is composed again here on the kind's own fill.
pub(crate) fn forced(t: &Tokens, kind: ButtonKind, shown: State, el: El) -> El {
    let c = &t.kit.c;
    let base = match kind {
        ButtonKind::Secondary => control_fill(t),
        ButtonKind::Danger => danger_fill(t),
        ButtonKind::DangerQuiet => {
            let (hover, press) = danger_quiet_steps(t);
            return match shown {
                State::Hover => el.fill(hover),
                State::Pressed => el.fill(press),
                _ => el,
            };
        },
        ButtonKind::Primary | ButtonKind::Ghost => return el,
    };
    match shown {
        State::Hover => el.fill(t.kit.on(c.hover, base)),
        State::Pressed => el.fill(t.kit.on(c.pressed, base)),
        _ => el,
    }
}

// Why: a disabled button of any kind is the dedicated disabled fill with
// the disabled text colour, never the live fill at half opacity, which
// read as an enabled button on a dark ground.
pub(crate) fn disabled(t: &Tokens, el: El) -> El {
    el.fill(t.kit.c.surface_disabled)
}

// Why: the disabled label is the theme's disabled text colour, lifted
// toward the base text by the least step at which it reaches the non-text
// ratio on the control fill: still plainly off beside an enabled label, but
// readable (the dark scheme's own disabled text sat at 2 to 1 there).
#[must_use]
pub fn disabled_ink(t: &Tokens) -> Color {
    contrast::deepen(
        t.colors.text_disabled,
        control_fill(t),
        t.kit.c.text_base,
        contrast::NON_TEXT,
    )
}

// Why: The fill of a secondary button: the first raised layer that stands
// off both grounds a control sits on, the window (`page`) and a card
// (`layer_01`), since it has no outline to separate it. A theme whose
// layers are translucent overlays has them composed over the window, so
// the fill is opaque in every brand.
#[must_use]
pub fn secondary_fill(t: &Tokens) -> Color {
    let c = &t.kit.c;
    let weakest = |fill: Color| ratio(fill, c.page).min(ratio(fill, c.layer_01));
    let candidates =
        [c.layer_02, c.layer_03, c.layer_04].map(|layer| c.page.mix(layer.alpha(1.0), layer.a));
    candidates
        .into_iter()
        .find(|fill| weakest(*fill) >= SEPARATE)
        .or_else(|| {
            candidates
                .into_iter()
                .max_by(|a, b| weakest(*a).total_cmp(&weakest(*b)))
        })
        .unwrap_or(candidates[0])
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

// Why: a control's fill is opaque on every ground: content is opaque, and a
// translucent tint over the material left a control's contrast at the
// wallpaper's mercy.
#[must_use]
pub fn control_fill(t: &Tokens) -> Color {
    secondary_fill(t)
}

// Why: the least luminance ratio at which a secondary button's fill reads
// as a resting shape beside the ground, a step above the bare 1.1 at which
// two flat fills merely differ.
const SEPARATE: f32 = 1.15;
