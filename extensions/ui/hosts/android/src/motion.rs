//! The device's reduce-motion setting, as the Kotlin activity reports it.
//!
//! Rune at the pin never reads it on Android: its platform preference
//! (`platform/preferences.rs`) answers `false` for every target but macOS,
//! Windows and Linux, so `Cx::is_reduced_motion` stays off whatever the
//! device says. The spike's activity reads `ValueAnimator.areAnimatorsEnabled()`
//! (off when the animator duration scale is 0, which "Remove animations" sets)
//! and puts it in the process environment before every resume, and the view
//! applies it as the commit's override.

use std::sync::atomic::{AtomicU8, Ordering};

use systemprompt_ui_components::theme::rune::Cx;

/// The variable the activity sets: `1` when the device removes animations.
pub const ENV: &str = "SYSTEMPROMPT_UI_REDUCED_MOTION";

/// Reads a reported value: `Some(true)` for `1`, `Some(false)` for `0`,
/// `None` when the activity reported nothing.
pub fn parse(value: Option<&str>) -> Option<bool> {
    match value.map(str::trim) {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    }
}

pub fn reported() -> Option<bool> {
    parse(std::env::var(ENV).ok().as_deref())
}

/// Applies the reported setting to this commit and logs each change, with
/// what Rune itself said, so logcat shows whether Rune followed the device.
pub fn follow_host<S: 'static>(cx: &mut Cx<S>) {
    static LAST: AtomicU8 = AtomicU8::new(u8::MAX);
    let rune_said = cx.is_reduced_motion();
    let host = reported();
    if host == Some(true) {
        cx.reduced_motion(true);
    }
    let now = u8::from(rune_said) | (u8::from(host == Some(true)) << 1);
    if LAST.swap(now, Ordering::Relaxed) != now {
        eprintln!(
            "systemprompt-ui: reduced motion: rune {rune_said}, device {host:?}, applied {}",
            cx.is_reduced_motion()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_reported_one_or_zero_counts() {
        assert_eq!(parse(Some("1")), Some(true));
        assert_eq!(parse(Some("0\n")), Some(false));
        assert_eq!(parse(Some("yes")), None);
        assert_eq!(parse(None), None);
    }
}
