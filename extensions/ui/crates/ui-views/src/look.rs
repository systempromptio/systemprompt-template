//! Small looks the views share: the quiet fill a message or a run of tool
//! rows sits on, figures set in tabular digits, the hit target and the height
//! of a control in a one-line action row, the tooltip that names a control
//! and its keys, the two motions a view may use (an overlay's fade and a
//! disclosure's height), and the refusing action of a pair drawn in the
//! danger tone without a filled block.

use systemprompt_ui_components::button::secondary_fill;
use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::shortcut::{self, Platform};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    Color, El, GrowthSpec, Spring, TextStyle, col, edge, row, text,
};
use systemprompt_ui_components::theme::rune_kit::{
    Button, ButtonMetrics, ButtonVariant, ControlSize, Spinner,
};
use systemprompt_ui_components::contrast;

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

// Why: the smallest side of anything pressable: the frame's rule, which
// floors a compact width at 44 pt whatever density the brand declares.
#[must_use]
pub fn hit(t: &Tokens, size: SizeClass) -> f32 {
    crate::frame::hit_target(t, size)
}

// Why: a control in a one-line action row is the kit's small button height
// on a desktop (the row sits under a text field, not in a toolbar) and the
// touch target on a phone.
#[must_use]
pub fn control_height(t: &Tokens, size: SizeClass) -> f32 {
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
pub fn tip(el: El, name: impl Into<String>, binding: Option<&str>) -> El {
    let el = el.help(name);
    match binding {
        Some(spec) => el.help_keys(shortcut::keys(spec, Platform::current())),
        None => el,
    }
}

// Why: the one entrance and exit an overlay (a picker, a popover) has: the
// kit's opacity fade, with no travel and no scale.
#[must_use]
pub fn fade(t: &Tokens, el: El) -> El {
    systemprompt_ui_components::motion::overlay(t, el)
}

// Why: Rune measures a virtual list only on a growth stack, but the
// native bar (section 4) wants rows to land at once and streaming text to
// append with no per-token motion: no feather, no word fade, and a spring
// shorter than one frame, so a height change has landed by the next frame.
const LANDS_AT_ONCE: f32 = 0.001;

#[must_use]
pub fn still_growth() -> GrowthSpec {
    GrowthSpec {
        spring: Spring::new(LANDS_AT_ONCE, 0.0),
        edge: edge::NO_MASK,
    }
}

// Why: content that folds and unfolds in place (a tool row, a reasoning
// block) changes height on the disclosure token; nothing else in a view
// moves.
#[must_use]
pub fn fold(t: &Tokens, el: El) -> El {
    systemprompt_ui_components::motion::disclosure(t, el)
}

// Why: a page's column: the frame owns the reading measure, so a page in
// the main area fills the column the frame gives it.
#[must_use]
pub fn column(key: &str, body: El) -> El {
    col().key(key.to_owned()).w_full().child(body)
}

// Why: the dim a disabled action takes, the kit's own disabled weight.
const DISABLED_OPACITY: f32 = 0.5;

/// The refusing action of a pair: the secondary box with danger ink and a
/// danger edge, busy with a spinner beside its label while its answer is in
/// flight.
pub struct DangerAction {
    pub key: String,
    pub label: &'static str,
    pub name: String,
    pub busy: bool,
    pub disabled: bool,
    pub height: f32,
}

#[must_use]
pub fn danger_action<S: 'static>(
    t: &Tokens,
    action: DangerAction,
    on_press: impl Fn(&mut S) + 'static,
) -> El {
    let k = &t.kit;
    let ink = k.c.danger.fg;
    let gap = t.layout.space.xs;
    let busy = action.busy;
    let spinner = busy.then(|| Spinner::new().size(t.icons.sm).build(k).key("spinner"));
    let label = action.label;
    let mut button = Button::new(label)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Regular)
        .label_with(move |font, _| {
            row()
                .gap(gap)
                .center_y()
                .children(spinner)
                .child(text(label).font(font).color(ink))
        });
    if !busy && !action.disabled {
        button = button.on_press(on_press);
    }
    button
        .build(k)
        .fill(secondary_fill(t))
        .border(edge(t), ink)
        .hover_border(ink)
        .key(action.key)
        .label(action.name)
        .busy(busy)
        .disabled(action.disabled)
        .opacity(if action.disabled {
            DISABLED_OPACITY
        } else {
            1.0
        })
        .min_h(action.height)
}
