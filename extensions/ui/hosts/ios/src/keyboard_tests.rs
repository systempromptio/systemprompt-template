//! The keyboard's motion as `UIKit` reports it, and the haptic codes the
//! Swift shell plays.

use systemprompt_ui_phone::HapticKind;

use crate::haptics;
use crate::keyboard::{KeyboardCurve, KeyboardMotion};

#[test]
fn uikit_curves_map_to_their_names_and_the_keyboard_curve_is_kept() {
    assert_eq!(KeyboardCurve::from_uikit(0), KeyboardCurve::EaseInOut);
    assert_eq!(KeyboardCurve::from_uikit(1), KeyboardCurve::EaseIn);
    assert_eq!(KeyboardCurve::from_uikit(2), KeyboardCurve::EaseOut);
    assert_eq!(KeyboardCurve::from_uikit(3), KeyboardCurve::Linear);
    assert_eq!(KeyboardCurve::from_uikit(7), KeyboardCurve::System(7));
    for raw in [0, 1, 2, 3, 7] {
        assert_eq!(KeyboardCurve::from_uikit(raw).uikit_raw(), raw);
    }
}

#[test]
fn a_keyboard_change_without_animation_has_no_duration() {
    assert!(KeyboardMotion::from_uikit(0.0, 7).duration.abs() < f64::EPSILON);
    assert!(KeyboardMotion::from_uikit(-1.0, 7).duration.abs() < f64::EPSILON);
    assert!(KeyboardMotion::from_uikit(f64::NAN, 7).duration.abs() < f64::EPSILON);
    let motion = KeyboardMotion::from_uikit(0.25, 7);
    assert!((motion.duration - 0.25).abs() < f64::EPSILON);
    assert!((KeyboardMotion::from_uikit(0.0, 7).progress(0.0) - 1.0).abs() < f64::EPSILON);
}

#[test]
fn every_curve_starts_at_zero_ends_at_one_and_never_goes_back() {
    for raw in [0, 1, 2, 3, 7] {
        let curve = KeyboardCurve::from_uikit(raw);
        assert!(curve.progress(0.0).abs() < 1e-6, "{curve:?} at 0");
        assert!((curve.progress(1.0) - 1.0).abs() < 1e-6, "{curve:?} at 1");
        let mut last = 0.0;
        for step in 1..=100 {
            let now = curve.progress(f64::from(step) / 100.0);
            assert!(now + 1e-9 >= last, "{curve:?} went back at {step}");
            last = now;
        }
    }
    let linear = KeyboardCurve::Linear.progress(0.3);
    assert!((linear - 0.3).abs() < 1e-6, "{linear}");
    let motion = KeyboardMotion::from_uikit(0.5, 0);
    assert!(
        (motion.progress(0.25) - 0.5).abs() < 1e-3,
        "ease in-out is half way at half time"
    );
}

#[test]
fn every_haptic_has_its_own_code_in_the_bands_the_shell_plays() {
    let codes = [
        haptics::SELECTION,
        haptics::IMPACT_LIGHT,
        haptics::IMPACT_MEDIUM,
        haptics::IMPACT_HEAVY,
        haptics::IMPACT_SOFT,
        haptics::IMPACT_RIGID,
        haptics::NOTIFY_SUCCESS,
        haptics::NOTIFY_WARNING,
        haptics::NOTIFY_ERROR,
    ];
    let mut sorted = codes.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), codes.len());
    assert_eq!(haptics::SELECTION, 1);
    assert_eq!(
        [
            haptics::IMPACT_LIGHT,
            haptics::IMPACT_MEDIUM,
            haptics::IMPACT_HEAVY,
            haptics::IMPACT_SOFT,
            haptics::IMPACT_RIGID
        ],
        [10, 11, 12, 13, 14]
    );
    assert_eq!(
        [
            haptics::NOTIFY_SUCCESS,
            haptics::NOTIFY_WARNING,
            haptics::NOTIFY_ERROR
        ],
        [20, 21, 22]
    );
}

#[test]
fn the_phone_shells_haptics_are_played_as_notifications_and_a_rigid_tap() {
    assert_eq!(
        haptics::phone_code(HapticKind::Commit),
        haptics::NOTIFY_SUCCESS
    );
    assert_eq!(
        haptics::phone_code(HapticKind::Deny),
        haptics::NOTIFY_WARNING
    );
    assert_eq!(
        haptics::phone_code(HapticKind::Refused),
        haptics::NOTIFY_ERROR
    );
    assert_eq!(haptics::phone_code(HapticKind::Snap), haptics::IMPACT_RIGID);
}
