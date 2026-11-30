//! The on-screen keyboard's motion as UIKit reports it with each frame
//! change (`UIKeyboardAnimationDurationUserInfoKey` and
//! `UIKeyboardAnimationCurveUserInfoKey`), so a view that follows the
//! keyboard's inset can move with the keyboard rather than jump to it.
//!
//! The Swift shell passes the two values through `sp_ui_set_keyboard_motion`
//! before the inset itself; the host keeps the last motion
//! (`host::Driver::keyboard_motion`) and hands it to the phone state
//! (`PhoneState::set_keyboard_motion`) on its next poll. Rune itself has no
//! setting for it at the pin.

/// The timing curve of a keyboard animation: one of UIKit's four
/// `UIView.AnimationCurve` values, or the curve the keyboard itself uses,
/// which UIKit reports with a raw value outside them (7 on every iOS since 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardCurve {
    EaseInOut,
    EaseIn,
    EaseOut,
    Linear,
    System(i64),
}

impl KeyboardCurve {
    /// The curve a `UIView.AnimationCurve` raw value names.
    pub const fn from_uikit(raw: i64) -> Self {
        match raw {
            0 => Self::EaseInOut,
            1 => Self::EaseIn,
            2 => Self::EaseOut,
            3 => Self::Linear,
            other => Self::System(other),
        }
    }

    /// The `UIView.AnimationCurve` raw value of the curve.
    pub const fn uikit_raw(self) -> i64 {
        match self {
            Self::EaseInOut => 0,
            Self::EaseIn => 1,
            Self::EaseOut => 2,
            Self::Linear => 3,
            Self::System(raw) => raw,
        }
    }

    /// The cubic Bezier control points (x1, y1, x2, y2) the curve is drawn
    /// with. UIKit's named curves are Core Animation's; the keyboard's own
    /// curve is a spring that is not published, and this is its usual
    /// approximation.
    pub const fn control_points(self) -> [f64; 4] {
        match self {
            Self::EaseInOut => [0.42, 0.0, 0.58, 1.0],
            Self::EaseIn => [0.42, 0.0, 1.0, 1.0],
            Self::EaseOut => [0.0, 0.0, 0.58, 1.0],
            Self::Linear => [0.0, 0.0, 1.0, 1.0],
            Self::System(_) => [0.38, 0.7, 0.125, 1.0],
        }
    }

    /// How far along the animation is (0 to 1) at time fraction `t` (0 to 1).
    pub fn progress(self, t: f64) -> f64 {
        let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
        let [x1, y1, x2, y2] = self.control_points();
        let bezier = |a: f64, b: f64, s: f64| {
            let r = 1.0 - s;
            let first = 3.0 * r * r * s * a;
            let second = (3.0 * r * s * s).mul_add(b, first);
            (s * s).mul_add(s, second)
        };
        // Why: x(s) is monotonic on [0, 1] for these control points, so
        // bisection finds the parameter for t to well under a pixel.
        let (mut low, mut high) = (0.0_f64, 1.0_f64);
        for _ in 0..40 {
            let mid = f64::midpoint(low, high);
            if bezier(x1, x2, mid) < t {
                low = mid;
            } else {
                high = mid;
            }
        }
        bezier(y1, y2, f64::midpoint(low, high))
    }
}

/// One keyboard animation: how long it takes, in seconds, and its curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyboardMotion {
    pub duration: f64,
    pub curve: KeyboardCurve,
}

impl KeyboardMotion {
    /// The motion from UIKit's two values; a duration that is not a positive
    /// number (a keyboard change with no animation reports 0) is 0.
    pub fn from_uikit(duration: f64, curve: i64) -> Self {
        Self {
            duration: if duration.is_finite() && duration > 0.0 {
                duration
            } else {
                0.0
            },
            curve: KeyboardCurve::from_uikit(curve),
        }
    }

    /// How far along the animation is `elapsed` seconds after it started.
    pub fn progress(self, elapsed: f64) -> f64 {
        if self.duration <= 0.0 {
            return 1.0;
        }
        self.curve.progress(elapsed / self.duration)
    }
}
