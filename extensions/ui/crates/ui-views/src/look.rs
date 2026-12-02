//! Small looks the views share: the quiet fill a message or a run of tool
//! rows sits on, figures set in tabular digits, the hit target and the height
//! of a control in a one-line action row, the tooltip that names a control
//! and its keys, and the two motions a view may use (an overlay's fade and a
//! disclosure's height).

use systemprompt_ui_components::contrast;
use systemprompt_ui_components::shortcut::{self, Platform};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Color, El, GrowthSpec, TextStyle, col, edge};
use systemprompt_ui_components::theme::rune_kit::{ButtonMetrics, ControlSize};

// Why: OpenType tabular figures, so a count that changes keeps its width
// and a column of durations lines up.
const TABULAR: &str = "'tnum' 1";

// Why: the least luminance ratio at which a fill reads as its own shape on
// the main surface rather than as the surface itself.
const SEPARATE: f32 = 1.1;

#[must_use]
pub(crate) const fn tabular(style: TextStyle) -> TextStyle {
    TextStyle {
        features: TABULAR,
        ..style
    }
}

// Why: the neutral raised fill under the person's message and a run of tool
// rows: the first layer that stands off the main surface in this scheme.
#[must_use]
pub(crate) fn quiet_fill(t: &Tokens) -> Color {
    let c = &t.kit.c;
    contrast::first_reaching(
        &[c.layer_02, c.layer_03],
        surface::fill(t, Elevation::Raised),
        SEPARATE,
    )
}

// Why: the smallest side of anything pressable: the frame's rule, which
// floors a compact width at 44 pt whatever density the brand declares.
#[must_use]
pub(crate) const fn hit(t: &Tokens, size: SizeClass) -> f32 {
    crate::frame::hit_target(t, size)
}

// Why: a control in a one-line action row is the kit's small button height
// on a desktop (the row sits under a text field, not in a toolbar) and the
// touch target on a phone.
#[must_use]
pub(crate) fn control_height(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        hit(t, size)
    } else {
        t.kit
            .metrics
            .button
            .unwrap_or_else(|| ButtonMetrics::kit(&t.kit))
            .get(ControlSize::Small)
            .height
    }
}

// Why: a control's name and its keys live in its tooltip, never inside the
// control (native bar N3); `binding` is in the kit's neutral notation.
#[must_use]
pub(crate) fn tip(el: El, name: impl Into<String>, binding: Option<&str>) -> El {
    let el = el.help(name);
    match binding {
        Some(spec) => el.help_keys(shortcut::keys(spec, Platform::current())),
        None => el,
    }
}

// Why: the native bar (section 4) wants rows to land at once and streaming
// text to append with no per-token motion: no feather, no word fade, and the
// theme's landing spring, shorter than one frame.
#[must_use]
pub(crate) const fn still_growth(t: &Tokens) -> GrowthSpec {
    GrowthSpec {
        spring: t.motion.landing,
        edge: edge::NO_MASK,
    }
}

// Why: content that folds and unfolds in place (a tool row, a reasoning
// block) changes height on the disclosure token; nothing else in a view
// moves.
#[must_use]
pub(crate) fn fold(t: &Tokens, el: El) -> El {
    systemprompt_ui_components::motion::disclosure(t, el)
}

// Why: a page's column: the frame owns the reading measure, so a page in
// the main area fills the column the frame gives it.
#[must_use]
pub(crate) fn column(key: &str, body: El) -> El {
    col().key(key.to_owned()).w_full().child(body)
}
