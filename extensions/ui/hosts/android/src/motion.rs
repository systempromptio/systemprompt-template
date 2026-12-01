//! The device's reduce-motion setting, as the Kotlin activity reports it.
//!
//! Rune at the pin never reads it on Android: its platform preference
//! (`platform/preferences.rs`) answers `false` for every target but macOS,
//! Windows and Linux, so `Cx::is_reduced_motion` stays off whatever the
//! device says. The activity (`io.systemprompt.mobile.MainActivity`) reads
//! `ValueAnimator.areAnimatorsEnabled()` (off when the animator duration scale
//! is 0, which "Remove animations" sets) and puts it in the process environment
//! before the library loads, which the host's setup reads, then sends it on
//! every resume through `nativeReducedMotion`, which lands in
//! `PhoneState::set_reduced_motion` so the view runs again and a live change
//! is followed.

use std::sync::{Mutex, PoisonError};

use systemprompt_ui_components::theme::rune::AppHandle;
use systemprompt_ui_phone::PhoneState;

pub const ENV: &str = "SYSTEMPROMPT_UI_REDUCED_MOTION";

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

/// The running app's handle, kept per process so the JNI entry, which the
/// activity calls on its own main thread, can reach the state; a view made
/// again replaces it.
#[derive(Debug, Clone, Copy)]
pub struct Live;

static HANDLE: Mutex<Option<AppHandle<PhoneState>>> = Mutex::new(None);

impl Live {
    pub fn install(handle: AppHandle<PhoneState>) {
        *HANDLE.lock().unwrap_or_else(PoisonError::into_inner) = Some(handle);
    }

    pub fn send(reduced: bool) -> bool {
        let handle = HANDLE
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        handle.is_some_and(|handle| {
            handle.update_if(move |s: &mut PhoneState, _| {
                let changed = s.reduced_motion != reduced;
                s.set_reduced_motion(reduced);
                changed
            });
            true
        })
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
