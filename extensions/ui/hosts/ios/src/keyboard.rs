//! The on-screen keyboard's motion as `UIKit` reports it with each frame change
//! (`UIKeyboardAnimationDurationUserInfoKey` and
//! `UIKeyboardAnimationCurveUserInfoKey`),
//!
//! so a view that follows the keyboard's inset can move with the keyboard
//! rather than jump to it.
//!
//! The Swift shell passes the two values through `sp_ui_set_keyboard_motion`
//! before the inset itself; the host hands the last motion to the phone state
//! (`PhoneState::set_keyboard_motion`) on its next poll, which reads its
//! duration for the theme's keyboard spring. Rune itself has no setting for it
//! at the pin.

/// The timing curve of a keyboard animation:
///
/// one of `UIKit`'s four `UIView.AnimationCurve` values, or the curve the
/// keyboard itself uses, which `UIKit` reports with a raw value outside them (7
/// on every iOS since 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardCurve {
    EaseInOut,
    EaseIn,
    EaseOut,
    Linear,
    System(i64),
}

impl KeyboardCurve {
    pub const fn from_uikit(raw: i64) -> Self {
        match raw {
            0 => Self::EaseInOut,
            1 => Self::EaseIn,
            2 => Self::EaseOut,
            3 => Self::Linear,
            other => Self::System(other),
        }
    }

    pub const fn uikit_raw(self) -> i64 {
        match self {
            Self::EaseInOut => 0,
            Self::EaseIn => 1,
            Self::EaseOut => 2,
            Self::Linear => 3,
            Self::System(raw) => raw,
        }
    }
}

/// One keyboard animation: how long it takes, in seconds, and its curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyboardMotion {
    pub duration: f64,
    pub curve: KeyboardCurve,
}

impl KeyboardMotion {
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
}
