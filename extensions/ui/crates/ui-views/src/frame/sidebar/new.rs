//! New session, the sidebar's one filled primary: the kit's submit button
//! at the theme's control height, the plus glyph, and at Regular and Wide
//! its keys in a keycap at the trailing edge.

use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::motion::pressable;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Color, El, TextStyle, el, row, text};
use systemprompt_ui_components::theme::rune_kit::{Button, ButtonVariant, ControlSize, glyphs};

use super::super::commands::command;
use super::super::{Dispatch, FrameCommand, FrameIntent, SizeClass, hit_target, strings};

// Why: the keycap's ink as a share of the label's, so the keys read as a
// hint beside the label rather than a second label.
const KEY_INK: f32 = 0.7;

pub(super) fn new_session<S: 'static>(t: &Tokens, size: SizeClass, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
    let keys = if size.is_compact() {
        None
    } else {
        command(FrameIntent::NewSession.command_id()).and_then(FrameCommand::keybind_label)
    };
    let mut button = Button::new(strings::NEW_SESSION)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Regular)
        .icon(&glyphs::PLUS)
        .on_press(move |state: &mut S| send(state, FrameIntent::NewSession));
    if let Some(keys) = keys {
        button = button.shortcut(keys.clone()).label_with(label(t, keys));
    }
    // Why: one filled accent action per screen, and that is the composer's
    // Send: New session is the secondary box, a fill and an edge off the
    // panel.
    let mut built = button
        .build(&t.kit)
        .fill(systemprompt_ui_components::button::secondary_fill(t))
        .border(
            systemprompt_ui_components::layout::edge(t),
            t.kit.c.border_strong,
        )
        .key("new-session")
        .w_full();
    if size.is_compact() {
        built = built.min_h(hit_target(t, size));
    }
    row()
        .key("new-session-row")
        .w_full()
        .px(s.xs)
        .pb(s.xs)
        .child(pressable(t, built))
}

// Why: the label at the leading edge and the keys in a keycap at the
// trailing one, in the label's own font and ink, so the fill stays the one
// strong colour on the panel.
fn label(t: &Tokens, keys: String) -> impl FnOnce(TextStyle, Color) -> El + 'static {
    let s = t.layout.space;
    let mono = t.kit.ty.mono;
    let radius = t.kit.radius.sm;
    let edge = edge(t);
    move |font, ink| {
        let faint = ink.alpha(ink.a * KEY_INK);
        let cap = TextStyle {
            size: font.size,
            line_height: font.line_height,
            ..mono
        };
        row()
            .grow(1.0)
            .gap(s.xs)
            .center_y()
            .child(text(strings::NEW_SESSION).font(font).color(ink))
            .child(el().grow(1.0))
            .child(
                el().key("new-session-keys")
                    .px(s.xxs)
                    .radius(radius)
                    .border(edge, faint)
                    .child(text(keys).font(cap).color(faint)),
            )
    }
}
