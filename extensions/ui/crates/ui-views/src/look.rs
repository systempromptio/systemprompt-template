//! Small looks the conversation views share: the quiet fill a message or a
//! run of tool rows sits on, figures set in tabular digits, the hit target and
//! the height of a control in a one-line action row, a key binding drawn as
//! keycaps, the quiet inline alert a recoverable error takes, and the
//! refusing action of a pair drawn in the danger tone without a filled block.

use systemprompt_ui_components::button::secondary_fill;
use systemprompt_ui_components::contrast;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Color, El, Icon, LiveRegion, TextStyle, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::{
    Button, ButtonMetrics, ButtonVariant, ControlSize, Spinner,
};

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

// Why: a binding drawn as the kit's keycaps, under a key of its own.
#[must_use]
pub fn keycaps(t: &Tokens, key: impl Into<String>, binding: &str) -> El {
    systemprompt_ui_components::palette::keycaps(t, binding).key(key)
}

// Why: the keys that act here, each the kit's keycaps and a word; hidden
// from the accessibility tree, since each control already names its key.
#[must_use]
pub fn key_hints(t: &Tokens, hints: &[(&str, &str)]) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    row()
        .key("key-hints")
        .gap(s.md)
        .center_y()
        .a11y_hidden()
        .children(hints.iter().map(|(key, what)| {
            row()
                .gap(s.xxs)
                .center_y()
                .child(systemprompt_ui_components::palette::keycaps(t, key))
                .child(text((*what).to_owned()).font(k.ty.small).color(k.c.text_muted))
        }))
}

// Why: a page's column: the frame owns the reading measure, so a page in
// the main area fills the column the frame gives it.
#[must_use]
pub fn column(key: &str, body: El) -> El {
    col().key(key.to_owned()).w_full().child(body)
}

// Why: a recoverable error sits in the flow as a line of the tone's ink
// beside its glyph, with no filled block, so it reads as a note on the thing
// it belongs to; the heavy banner stays for what blocks the view.
#[must_use]
pub fn inline_alert(
    t: &Tokens,
    key: impl Into<String>,
    tone: Tone,
    glyph: &'static Icon,
    title: &str,
    message: String,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let ink = tone.colors(t).fg;
    let mut copy = col().grow(1.0).shrink().min_w(s.none).gap(s.xxs);
    if !title.is_empty() {
        copy = copy.child(
            text(title.to_owned())
                .font(k.ty.small_medium)
                .color(k.c.text_base)
                .a11y_hidden(),
        );
    }
    copy = copy.child(
        text(message.clone())
            .font(k.ty.small)
            .color(ink)
            .wrap()
            .w_full()
            .a11y_hidden(),
    );
    let name = if title.is_empty() {
        message.clone()
    } else {
        title.to_owned()
    };
    row()
        .key(key)
        .role(tone.role())
        .label(name)
        .description(message)
        .w_full()
        .gap(s.xs)
        .live_region(LiveRegion::Polite)
        .child(icon(glyph, t.icons.sm).color(ink).a11y_hidden())
        .child(copy)
}

// Why: the dim a disabled action takes, drawn on the control token so it
// cross-fades with the fill (the kit's own dim lands at once).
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
    let el = button
        .build(k)
        .fill(secondary_fill(t))
        .border(edge(t), ink)
        .hover_border(ink)
        .key(action.key)
        .label(action.name)
        .busy(busy)
        .disabled(action.disabled)
        .opacity(if action.disabled { DISABLED_OPACITY } else { 1.0 })
        .opacity_motion(t.motion.control)
        .min_h(action.height);
    if busy || action.disabled {
        return el;
    }
    systemprompt_ui_components::motion::pressable(t, el)
}
