//! The window's native appearance: the colour scheme the person chose in
//! Settings, handed to Rune so the system's own surfaces agree with the tokens.
//!
//! The view draws in the chosen scheme, but a native material (macOS
//! vibrancy, the Windows backdrop), the title bar and the system menus follow
//! the *system* appearance unless the app overrides it. Without this, Light
//! chosen under a dark system leaves light text over a dark material.

use std::sync::atomic::{AtomicU8, Ordering};

use systemprompt_ui_views::components::theme::rune::{AppHandle, ColorScheme};
use systemprompt_ui_views::settings::ThemeChoice;

/// What `follow` has applied so far: nothing.
pub const NONE: u8 = u8::MAX;

// Why: APPLIED is per process, because Rune's `AppHandle` (the external
// system) holds one app-wide scheme.
static APPLIED: AtomicU8 = AtomicU8::new(NONE);

/// The native scheme a choice stands for; System gives the choice back to the
/// operating system.
#[must_use]
pub const fn scheme_of(choice: ThemeChoice) -> ColorScheme {
    match choice {
        ThemeChoice::System => ColorScheme::System,
        ThemeChoice::Light => ColorScheme::Light,
        ThemeChoice::Dark => ColorScheme::Dark,
    }
}

/// The decision `follow` takes for a choice given what was applied before:
/// what is applied now, and whether the system is asked at all (only when the
/// choice changed).
#[must_use]
pub const fn apply_step(applied: u8, choice: ThemeChoice) -> (u8, bool) {
    (code(choice), applied != code(choice))
}

const fn code(choice: ThemeChoice) -> u8 {
    match choice {
        ThemeChoice::System => 0,
        ThemeChoice::Light => 1,
        ThemeChoice::Dark => 2,
    }
}

// Why: Rune's `AppHandle::set_color_scheme` is app-wide on every system
// (`NSApplication.appearance` on macOS, each window left on System on
// Windows and Linux, windows made later included), so one call serves all
// three; it is asked only when the choice changed, at start-up and after.
pub fn follow<S: 'static>(handle: &AppHandle<S>, choice: ThemeChoice) {
    let (now, apply) = apply_step(APPLIED.load(Ordering::Relaxed), choice);
    APPLIED.store(now, Ordering::Relaxed);
    if !apply {
        return;
    }
    tracing::debug!(?choice, "the window's native appearance follows the choice");
    handle.set_color_scheme(scheme_of(choice));
}
