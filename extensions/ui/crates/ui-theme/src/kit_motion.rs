//! The native bar's motion for the kit and for [`Motion`]: Fluent's
//! durations and curves from `fixed`, the theme's springs and pulse.

use rune::{Anim, Easing, Spring};
use systemprompt_theme_decl::{LoopName, SpringName};

use crate::ext::Motion;
use crate::fixed::{
    ACCELERATE, DECELERATE, DIALOG_FROM, DIM_FALLOFF, DRAWER, DRIFT, EMPHASIS, FAST, FLYOUT_RISE,
    KEYBOARD, LANDING, LAYOUT, MESSAGE_RISE, NAV, NORMAL, OVERLAY_IN, OVERLAY_OUT,
    RELEASE_LOOKAHEAD, SHEET, SLOW, STAGGER_MAX, STAGGER_STEP, TOAST_TIMEOUT,
};
use crate::reader::Reader;

const fn curve(p: [f32; 4]) -> Easing {
    Easing::cubic(p[0], p[1], p[2], p[3])
}

// Why: hover and press are a colour change over Fluent's `fast` with no
// movement, and a control's state lands at once (native bar N1, N2);
// popups and rows open on the native bar's own durations.
pub(crate) fn kit_motion() -> rune_kit::Motion {
    let tone = Anim::from(rune::Curve::tween(FAST, curve(DECELERATE)));
    rune_kit::Motion {
        control: Spring::NONE,
        overlay: Spring::new(OVERLAY_IN, 0.0),
        disclosure: Spring::new(LAYOUT, 0.0),
        hover: Some((tone, tone)),
        // Why: a press is a deeper tone at once, on the desktop as on the
        // phone (Material's touch feedback lands in a frame).
        press: Some((Anim::INSTANT, Anim::INSTANT)),
    }
}

pub(crate) fn motion(r: &Reader<'_>) -> Motion {
    Motion {
        fast: FAST,
        normal: NORMAL,
        slow: SLOW,
        emphasis: EMPHASIS,
        decelerate: Motion::DECELERATE,
        accelerate: curve(ACCELERATE),
        layout: Spring::new(LAYOUT, 0.0),
        stagger_step: STAGGER_STEP,
        stagger_max: STAGGER_MAX,
        flyout_rise: FLYOUT_RISE,
        message_rise: MESSAGE_RISE,
        dialog_from: DIALOG_FROM,
        control: r.spring(SpringName::Control),
        hover: r.spring(SpringName::Hover),
        press: r.spring(SpringName::Press),
        overlay: Spring::new(OVERLAY_IN, 0.0),
        overlay_in: OVERLAY_IN,
        overlay_out: OVERLAY_OUT,
        panel: Spring::new(LAYOUT, 0.0),
        disclosure: Spring::new(LAYOUT, 0.0),
        reflow: Spring::new(LAYOUT, 0.0),
        landing: Spring::new(LANDING, 0.0),
        pulse_period: r.period(LoopName::Pulse),
        toast_timeout: TOAST_TIMEOUT,
        nav: Spring::new(NAV, 0.0),
        drawer: Spring::new(DRAWER, 0.0),
        sheet: Spring::new(SHEET, 0.0),
        keyboard: KEYBOARD,
        release_lookahead: RELEASE_LOOKAHEAD,
        drift: DRIFT,
        dim_falloff: DIM_FALLOFF,
    }
}
