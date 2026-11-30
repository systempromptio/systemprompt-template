//! The device's reduce-motion setting, as the Kotlin activity reports it.
//!
//! Rune at the pin never reads it on Android: its platform preference
//! (`platform/preferences.rs`) answers `false` for every target but macOS,
//! Windows and Linux, so `Cx::is_reduced_motion` stays off whatever the
//! device says. The activity (`io.systemprompt.mobile.MainActivity`) reads
//! `ValueAnimator.areAnimatorsEnabled()` (off when the animator duration scale
//! is 0, which "Remove animations" sets) and puts it in the process environment
//! before the library loads, then sends it on every resume through
//! `nativeReducedMotion`, which stores it in the shell's state so the view
//! runs again and a live change is followed.

use std::sync::atomic::{AtomicU8, Ordering};

use systemprompt_ui_components::theme::rune::{AppHandle, Cx};

use systemprompt_ui_views::phone::PhoneShell;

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

// Why: `live` is what the activity last sent on resume through
// `nativeReducedMotion`; before the first resume the environment holds it.
pub fn follow_host<S: 'static>(cx: &mut Cx<S>, live: Option<bool>) {
    static LAST: AtomicU8 = AtomicU8::new(u8::MAX);
    let rune_said = cx.is_reduced_motion();
    let host = live.or_else(reported);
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

/// The last setting the activity sent, kept per process so the JNI entry can
/// reach the running app.
pub struct Live;

thread_local! {
    static HANDLE: std::cell::RefCell<Option<AppHandle<PhoneShell>>> = const { std::cell::RefCell::new(None) };
}

impl Live {
    pub fn install(handle: AppHandle<PhoneShell>) {
        HANDLE.with(|slot| *slot.borrow_mut() = Some(handle));
    }

    pub fn send(reduced: bool) -> bool {
        HANDLE.with(|slot| {
            slot.borrow().as_ref().is_some_and(|handle| {
                handle.update_if(move |s: &mut PhoneShell, _| {
                    let changed = s.reduced_motion != Some(reduced);
                    s.reduced_motion = Some(reduced);
                    changed
                });
                true
            })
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
