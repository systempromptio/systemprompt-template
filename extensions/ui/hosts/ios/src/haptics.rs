//! Haptics Rune asks for (`Tx::haptic`), as the one-byte codes the Swift
//! shell plays with `UIFeedbackGenerator`s on its own view. Rune leaves
//! playing them to the host: iOS wants the generator made with the host's view
//! on the main thread.

use systemprompt_ui_components::theme::rune::{Haptic, HapticOutcome, ImpactStrength};
use systemprompt_ui_phone::HapticKind;

pub const SELECTION: u8 = 1;
pub const IMPACT_LIGHT: u8 = 10;
pub const IMPACT_MEDIUM: u8 = 11;
pub const IMPACT_HEAVY: u8 = 12;
pub const IMPACT_SOFT: u8 = 13;
pub const IMPACT_RIGID: u8 = 14;
pub const NOTIFY_SUCCESS: u8 = 20;
pub const NOTIFY_WARNING: u8 = 21;
pub const NOTIFY_ERROR: u8 = 22;

pub const fn code(haptic: Haptic) -> u8 {
    match haptic {
        Haptic::Selection => SELECTION,
        Haptic::Impact(ImpactStrength::Light) => IMPACT_LIGHT,
        Haptic::Impact(ImpactStrength::Medium) => IMPACT_MEDIUM,
        Haptic::Impact(ImpactStrength::Heavy) => IMPACT_HEAVY,
        Haptic::Impact(ImpactStrength::Soft) => IMPACT_SOFT,
        Haptic::Impact(ImpactStrength::Rigid) => IMPACT_RIGID,
        Haptic::Notify(HapticOutcome::Success) => NOTIFY_SUCCESS,
        Haptic::Notify(HapticOutcome::Warning) => NOTIFY_WARNING,
        Haptic::Notify(HapticOutcome::Error) => NOTIFY_ERROR,
    }
}

/// The code for a haptic the phone shell asks of the device
/// (`DevicePlatform::haptic`): a decision that went through is a success, a
/// denial a warning, a refused action an error, and the step that asks to
/// confirm a widening a rigid tap.
pub const fn phone_code(kind: HapticKind) -> u8 {
    match kind {
        HapticKind::Commit => NOTIFY_SUCCESS,
        HapticKind::Deny => NOTIFY_WARNING,
        HapticKind::Refused => NOTIFY_ERROR,
        HapticKind::Snap => IMPACT_RIGID,
    }
}
