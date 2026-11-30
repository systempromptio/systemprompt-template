//! New session, the sidebar's one filled primary: the kit's submit button
//! at the theme's control height, the plus glyph, and at Regular and Wide
//! its keys in a keycap at the trailing edge.

use systemprompt_ui_components::motion::pressable;
use systemprompt_ui_components::shortcut::{self, Keycaps, Platform};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Color, El, TextStyle, el, row, text};
use systemprompt_ui_components::theme::rune_kit::{Button, ButtonVariant, ControlSize, glyphs};

use super::super::commands::command;
use super::super::{Dispatch, FrameIntent, SizeClass, hit_target, strings};
use crate::composer::INPUT_KEY;

pub(super) fn new_session<S: 'static>(t: &Tokens, size: SizeClass, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
    let spec = if size.is_compact() {
        None
    } else {
        command(FrameIntent::NewSession.command_id()).and_then(|c| c.keybind)
    };
    let mut button = Button::new(strings::NEW_SESSION)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Regular)
        .icon(&glyphs::PLUS)
        // Why: the kit makes a pressable button focusable; the frame's own
        // press below replaces this one to move focus as well.
        .on_press(move |state: &mut S| send(state, FrameIntent::NewSession));
    if let Some(spec) = spec {
        button = button
            .shortcut(shortcut::format(spec, Platform::current()))
            .label_with(label(t, spec));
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
        .child(pressable(t, built).on_press_tx(move |state: &mut S, tx| {
            send(state, FrameIntent::NewSession);
            // Why: a new session is for typing in; its composer takes focus.
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        }))
}

// Why: the label at the leading edge and the kit's keycaps at the trailing
// one, so the fill stays the one strong colour on the panel.
fn label(t: &Tokens, spec: &'static str) -> impl FnOnce(TextStyle, Color) -> El + 'static {
    let s = t.layout.space;
    let caps = Keycaps::new(spec).build(t).key("new-session-keys");
    move |font, ink| {
        row()
            .grow(1.0)
            .gap(s.xs)
            .center_y()
            .child(text(strings::NEW_SESSION).font(font).color(ink))
            .child(el().grow(1.0))
            .child(caps)
    }
}
