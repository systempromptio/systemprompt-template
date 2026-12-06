//! The send motion: a send plays a one-shot launch on Send (a lift on the
//! landing spring and a ring that fades on the decelerate curve), and Enter
//! with nothing written shakes the composer instead of doing nothing. The
//! stamp is the composer's state, set by the same key and press that send,
//! so a repeat restarts it; the host's clock moves it on (`tick`) and clears
//! it when it ends. Under reduced motion nothing moves: a brief tint on the
//! same element stands in for the movement.

use std::f32::consts::TAU;

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::dot_ink;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Anim, El, el};

use super::ComposerState;
use crate::look;

pub const SEND_RING_KEY: &str = "send-ring";
pub const SEND_TINT_KEY: &str = "send-tint";
pub const SHAKE_TINT_KEY: &str = "composer-shake-tint";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendMotionKind {
    Launch,
    Shake,
}

// Why: `at` is the window clock (`Tx::clock`) when the key or press landed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SendMotion {
    pub kind: SendMotionKind,
    pub at: f64,
}

// Why: what one frame of the motion draws: the element's offset, the
// ring's opacity and reach (a multiple of Send's size) and the reduced
// motion tint's opacity.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MotionFrame {
    pub offset: [f32; 2],
    pub ring: f32,
    pub reach: f32,
    pub tint: f32,
}

impl MotionFrame {
    #[must_use]
    pub fn moves(&self) -> bool {
        self.offset != [0.0, 0.0] || self.ring > 0.0
    }
}

// Why: the ring starts at this opacity and leaves Send to this multiple of
// its size, as DynWork's launch ring does; the shake swings this many times.
const RING_FROM: f32 = 0.5;
const RING_REACH: f32 = 1.6;
const SWINGS: f32 = 3.0;

fn length(t: &Tokens, kind: SendMotionKind, reduced: bool) -> f64 {
    if reduced {
        return f64::from(t.motion.normal);
    }
    match kind {
        SendMotionKind::Launch | SendMotionKind::Shake => f64::from(t.motion.emphasis),
    }
}

impl ComposerState {
    pub const fn stamp(&mut self, kind: SendMotionKind, now: f64) {
        self.motion = Some(SendMotion { kind, at: now });
        self.clock = now;
    }

    // Why: the host calls this with its clock each frame while it returns
    // true; the stamp clears once its motion has ended.
    pub fn tick(&mut self, t: &Tokens, now: f64, reduced: bool) -> bool {
        self.clock = now;
        if let Some(m) = self.motion
            && now - m.at >= length(t, m.kind, reduced)
        {
            self.motion = None;
        }
        self.motion.is_some()
    }
}

#[must_use]
pub fn motion_frame(t: &Tokens, composer: &ComposerState, reduced: bool) -> MotionFrame {
    let Some(m) = composer.motion else {
        return MotionFrame::default();
    };
    let span = length(t, m.kind, reduced);
    let age = composer.clock - m.at;
    if !(0.0..span).contains(&age) {
        return MotionFrame::default();
    }
    let p = (age / span) as f32;
    let eased = t.motion.decelerate.eval(p);
    if reduced {
        return MotionFrame {
            tint: 1.0 - eased,
            ..MotionFrame::default()
        };
    }
    let s = &t.layout.space;
    match m.kind {
        // Why: Send rises to the xs space and drops back over the motion's
        // span; the landing spring settles before a frame is drawn at the
        // emphasis length, so the lift follows the span instead.
        SendMotionKind::Launch => {
            let lift = -s.xs * (std::f32::consts::PI * p).sin();
            MotionFrame {
                offset: [s.none, lift],
                ring: RING_FROM * (1.0 - eased),
                reach: (RING_REACH - 1.0).mul_add(eased, 1.0),
                tint: 0.0,
            }
        },
        SendMotionKind::Shake => MotionFrame {
            offset: [s.xs * (TAU * SWINGS * p).sin() * (1.0 - eased), s.none],
            ..MotionFrame::default()
        },
    }
}

fn tint(t: &Tokens, key: &str, radius: f32, opacity: f32) -> El {
    let none = t.layout.space.none;
    el().key(key.to_owned())
        .absolute(none, none)
        .w_full()
        .h_full()
        .radius(radius)
        .fill(t.colors.accent_subtle)
        .opacity(opacity)
        .a11y_hidden()
}

pub(super) fn launch(
    t: &Tokens,
    composer: &ComposerState,
    (size, reduced): (SizeClass, bool),
    button: El,
) -> El {
    let launching = matches!(composer.motion, Some(m) if m.kind == SendMotionKind::Launch);
    // Why: Send is always held in the same wrapper, so a stamp never moves
    // it in the tree and focus stays where it was.
    let frame = if launching {
        motion_frame(t, composer, reduced)
    } else {
        MotionFrame::default()
    };
    let none = t.layout.space.none;
    let round = look::control_height(t, size);
    let mut held = el()
        .offset(frame.offset[0], frame.offset[1])
        .offset_motion(Anim::INSTANT)
        .child(button);
    if frame.ring > 0.0 {
        held = held.child(
            el().key(SEND_RING_KEY)
                .absolute(none, none)
                .w(round)
                .h(round)
                .radius(t.layout.radius_full)
                .border(t.layout.hairline, dot_ink(t, Tone::Accent))
                .scale(frame.reach)
                .opacity(frame.ring)
                .a11y_hidden(),
        );
    }
    if frame.tint > 0.0 {
        held = held.child(tint(t, SEND_TINT_KEY, t.layout.radius_full, frame.tint));
    }
    held
}

pub(super) fn shake(t: &Tokens, composer: &ComposerState, reduced: bool, surface: El) -> El {
    let shaking = matches!(composer.motion, Some(m) if m.kind == SendMotionKind::Shake);
    // Why: the surface is always held in the same wrapper, so a shake never
    // moves the field in the tree and it keeps focus.
    let frame = if shaking {
        motion_frame(t, composer, reduced)
    } else {
        MotionFrame::default()
    };
    let mut held = el()
        .w_full()
        .offset(frame.offset[0], frame.offset[1])
        .offset_motion(Anim::INSTANT)
        .child(surface);
    if frame.tint > 0.0 {
        held = held.child(tint(t, SHAKE_TINT_KEY, t.layout.surface_radius, frame.tint));
    }
    held
}
