use serde_json::Value;
use systemprompt_ui_components::theme::{Embedded, UiTheme};

use super::overlays::{ALL, State, close, opener, view};
use crate::{STEP, info, runtime, tap, track};

// DynWork's spec 6.1, one row per keyframe it animates: the name, the duration
// token and its milliseconds, and the curve as a keyword or as its four
// control points. A row with no duration token (a loop) names the duration
// the theme declares for it.
const TRANSITIONS: [(&str, &str, f64, &str); 14] = [
    ("scale", "menu", 240.0, "c(0.2,0.9,0.3,1.15)"),
    ("out", "out", 160.0, "ease"),
    ("fade", "fade", 250.0, "ease"),
    ("fadeout", "base", 180.0, "ease"),
    ("soft", "base", 180.0, "ease-out"),
    ("in", "in", 320.0, "c(0.2,0.8,0.2,1)"),
    ("slide", "panel", 300.0, "c(0.2,0.8,0.2,1)"),
    ("slideout", "slideout", 200.0, "ease"),
    ("pop", "pop", 420.0, "c(0.2,0.9,0.25,1.2)"),
    ("pop-toast", "pop-toast", 380.0, "c(0.2,0.9,0.25,1.2)"),
    ("launch", "launch", 500.0, "c(0.5,0,0.3,1)"),
    ("ring", "ring", 600.0, "ease-out"),
    ("shake", "shake", 340.0, "ease"),
    ("switch", "switch", 220.0, "c(0.3,0.7,0.3,1.2)"),
];

// The loops and the flash, which no transition drives: their durations alone.
const LOOPS: [(&str, f64); 4] = [
    ("flash", 1200.0),
    ("blink", 900.0),
    ("spin-think", 2400.0),
    ("spin-load", 700.0),
];

fn declaration() -> Value {
    serde_json::from_str(Embedded::Dynwork.declaration()).expect("the declaration parses")
}

fn curve(easing: &Value) -> String {
    easing.as_str().map_or_else(
        || {
            let points = easing["cubic_bezier"]
                .as_array()
                .unwrap_or_else(|| panic!("{easing} is neither a keyword nor a curve"));
            let points: Vec<String> = points
                .iter()
                .map(|p| p.as_f64().expect("a control point").to_string())
                .collect();
            format!("c({})", points.join(","))
        },
        str::to_owned,
    )
}

fn milliseconds(d: &Value, token: &str) -> f64 {
    d["motion"]["durations"][token]
        .as_f64()
        .unwrap_or_else(|| panic!("no duration {token}"))
}

#[test]
fn every_dynwork_keyframe_declares_its_spec_duration_and_curve() {
    let d = declaration();
    for (name, duration, ms, expected) in TRANSITIONS {
        let transition = &d["motion"]["transitions"][name];
        assert_eq!(transition["duration"], duration, "{name}'s duration token");
        assert!((milliseconds(&d, duration) - ms).abs() < 1e-9, "{name}");
        let easing = transition["easing"].as_str().expect("an easing token");
        assert_eq!(curve(&d["motion"]["easings"][easing]), expected, "{name}");
    }
    for (name, ms) in LOOPS {
        assert!((milliseconds(&d, name) - ms).abs() < 1e-9, "{name}");
    }
}

// Why: a duration that equals one of the theme's springs rides that spring in
// the native kit (a hover or a press is a colour change over it); the three
// the kit sets on the native bar's own layout timings (a flyout, a
// disclosure, a panel) are never slower than DynWork's keyframe.
#[test]
fn each_duration_maps_to_a_kit_motion_token() {
    let d = declaration();
    let t = UiTheme::embedded(Embedded::Dynwork).tokens(false);
    let m = &t.motion;
    let springs = [
        ("base", f64::from(m.hover.duration)),
        ("chev", f64::from(m.control.duration)),
        ("switch", f64::from(m.control.duration)),
        ("fast", f64::from(m.press.duration)),
    ];
    for (token, native) in springs {
        let declared = milliseconds(&d, token) / 1000.0;
        assert!((declared - native).abs() < 1e-6, "{token}: {native}");
    }
    let layout = [
        ("menu", m.overlay_in),
        ("expand", m.slow),
        ("panel", m.slow),
    ];
    for (token, native) in layout {
        let declared = milliseconds(&d, token) / 1000.0;
        assert!(
            native > 0.0 && f64::from(native) <= declared + 1e-6,
            "{token}: {native}"
        );
    }
    let pulse = f64::from(m.pulse_period);
    assert!(pulse.mul_add(1000.0, -milliseconds(&d, "spin-think")).abs() < 1e-3);
}

// Why: reduced motion ends at rest. Every overlay, opened under the system's
// setting, settles whole (full opacity, no scale, still) and leaves when
// closed; none is left half-drawn.
#[test]
fn under_reduced_motion_every_overlay_ends_at_rest() {
    for (which, name, surface) in ALL {
        let mut rt = runtime(State { which, open: false }, view);
        rt.set_system_reduced_motion(true);
        tap(&mut rt, opener(which));
        for _ in 0..40 {
            rt.frame(STEP);
        }
        let settled = info(&rt, surface).unwrap_or_else(|| panic!("{name} is not shown"));
        assert!(
            settled.opacity > 0.999,
            "{name}: opacity {}",
            settled.opacity
        );
        assert!(
            (settled.scale - 1.0).abs() < 1e-3,
            "{name}: scale {}",
            settled.scale
        );
        for frame in track(&mut rt, surface, 5) {
            let (bounds, opacity) = frame.unwrap_or_else(|| panic!("{name} vanished"));
            assert_eq!(bounds, settled.rect, "{name} moved at rest");
            assert!(opacity > 0.999, "{name} flickered: {opacity}");
        }
        close(&mut rt, which);
        for _ in 0..40 {
            rt.frame(STEP);
        }
        assert!(info(&rt, surface).is_none(), "{name} did not leave");
    }
}
