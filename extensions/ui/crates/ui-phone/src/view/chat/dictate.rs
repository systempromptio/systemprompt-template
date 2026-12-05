//! The composer's mic.
//!
//! Dictation starts and stops from the capsule's trailing end, where the send
//! arrow sits once there is a draft, and the mic stays there while the
//! recogniser listens so the stop is under the same thumb. Listening tints the
//! mic and pulses a dot beside it (held still under reduced motion), and the
//! mic's name then says it stops.

use systemprompt_ui_components::composer::SendState;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{El, Haptic, Tx, el, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::{focus, grouped, motion};

use super::super::Ctx;
use super::super::words::ShellWords as W;
use crate::state::PhoneState;

pub(super) const DICTATE_KEY: &str = "dictate";
pub(super) const LISTENING_KEY: &str = "dictation-listening";

// Why: iOS Messages and Android's keyboard bar show the mic in send's place
// only while the draft is empty; a reply in flight shows Stop instead.
pub(super) const fn shown(listening: bool, state: SendState) -> bool {
    match state {
        SendState::Empty => true,
        SendState::Ready => listening,
        SendState::Sending | SendState::Streaming | SendState::Stopping => false,
    }
}

pub(super) fn mic(c: &Ctx<'_>, listening: bool) -> El {
    let t = c.t;
    let p = &t.phone;
    let label = if listening {
        W::StopDictation
    } else {
        W::Dictate
    }
    .text(c.locale);
    let mut circle = el()
        .key("dictate-circle")
        .size(t.layout.space.xl, t.layout.space.xl)
        .radius(t.layout.radius_full)
        .center()
        .a11y_hidden();
    circle = if listening {
        circle
            .fill(p.send_fill)
            .child(icon(&glyphs::MIC, t.icons.md).color(p.send_fg))
    } else {
        circle.child(icon(&glyphs::MIC, t.icons.md).color(p.text_secondary))
    };
    let hit = SizeClass::Compact.hit_target(t);
    let button = row()
        .key(DICTATE_KEY)
        .role("button")
        .label(label)
        .min_w(hit)
        .min_h(hit)
        .center()
        .radius(t.layout.radius_full)
        .focusable(true)
        .press_fill(p.pressed)
        .child(circle);
    let button = motion::pressable(t, focus::ring(t, button)).on_press_tx(
        |s: &mut PhoneState, tx: &mut Tx| {
            tx.haptic(Haptic::Selection);
            if s.listening {
                s.stop_dictation();
            } else {
                s.start_dictation();
            }
        },
    );
    let mut end = row().key("dictation").center_y();
    if listening {
        end = end.child(grouped::mark(
            t,
            LISTENING_KEY,
            W::Listening.text(c.locale),
            p.signal,
            true,
        ));
    }
    end.child(button)
}
