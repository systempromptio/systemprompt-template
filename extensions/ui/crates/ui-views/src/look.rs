//! Small looks the conversation views share: the quiet fill a message or a
//! run of tool rows sits on, figures set in tabular digits, the height of a
//! control in a one-line action row, and a key binding drawn as keycaps.

use systemprompt_ui_components::contrast;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Color, El, TextStyle, row, text};
use systemprompt_ui_components::theme::rune_kit::{ButtonMetrics, ControlSize};

// Why: OpenType tabular figures, so a count that changes keeps its width
// and a column of durations lines up.
const TABULAR: &str = "'tnum' 1";

// Why: the least luminance ratio at which a fill reads as its own shape on
// the main surface rather than as the surface itself.
const SEPARATE: f32 = 1.1;

#[must_use]
pub fn tabular(style: TextStyle) -> TextStyle {
    TextStyle {
        features: TABULAR,
        ..style
    }
}

// Why: the neutral raised fill under the person's message and a run of tool
// rows: the first layer that stands off the main surface in this scheme.
#[must_use]
pub fn quiet_fill(t: &Tokens) -> Color {
    let c = &t.kit.c;
    contrast::first_reaching(
        &[c.layer_02, c.layer_03],
        surface::fill(t, Elevation::Raised),
        SEPARATE,
    )
}

// Why: a control in a one-line action row is the kit's small button height
// on a desktop (the row sits under a text field, not in a toolbar) and the
// touch target on a phone.
#[must_use]
pub fn control_height(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        size.hit_target(t)
    } else {
        t.kit
            .metrics
            .button
            .unwrap_or_else(|| ButtonMetrics::kit(&t.kit))
            .get(ControlSize::Small)
            .height
    }
}

// Why: one keycap per key of a binding written `Cmd+Enter`, in the mono
// face at the small step on a hairline edge.
#[must_use]
pub fn keycaps(t: &Tokens, key: impl Into<String>, binding: &str) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    row()
        .key(key)
        .gap(s.xxs)
        .center_y()
        .a11y_hidden()
        .children(binding.split('+').map(|cap| {
            text(cap.to_owned())
                .font(k.ty.small)
                .color(k.c.text_muted)
                .px(s.xxs)
                .radius(k.radius.sm)
                .border(systemprompt_ui_components::layout::edge(t), k.c.border_base)
        }))
}
