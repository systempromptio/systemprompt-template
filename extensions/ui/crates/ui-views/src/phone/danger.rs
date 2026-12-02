//! The refusing action of a pair on the phone, drawn in the danger tone
//! without a filled block.

use systemprompt_ui_components::button::secondary_fill;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row, text};
use systemprompt_ui_components::theme::rune_kit::{Button, ButtonVariant, ControlSize, Spinner};

// Why: the dim a disabled action takes, the kit's own disabled weight.
const DISABLED_OPACITY: f32 = 0.5;

/// The refusing action of a pair: the secondary fill with danger ink and no
/// outline (N5), busy with a spinner beside its label while its answer is in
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
