//! The window's native appearance: the colour scheme the person chose in
//! Settings, handed to Rune so the system's own surfaces agree with the tokens.
//!
//! The view draws in the chosen scheme, but a native material (macOS
//! vibrancy, the Windows backdrop), the title bar and the system menus follow
//! the *system* appearance unless the app overrides it. Without this, Light
//! chosen under a dark system leaves light text over a dark material.
//!
//! `NONE` is what nothing applied yet is called, `scheme_of` the native scheme
//! a choice stands for (System gives it back to the operating system), and
//! `apply_step` the decision `follow` takes: what is applied now, and whether
//! the system is asked at all (only when the choice changed). The applied code
//! is held by the host's composition root, which passes it back in.

use systemprompt_ui_views::components::theme::rune::{AppHandle, ColorScheme};
use systemprompt_ui_views::settings::ThemeChoice;

pub const NONE: u8 = u8::MAX;

#[must_use]
pub const fn scheme_of(choice: ThemeChoice) -> ColorScheme {
    match choice {
        ThemeChoice::System => ColorScheme::System,
        ThemeChoice::Light => ColorScheme::Light,
        ThemeChoice::Dark => ColorScheme::Dark,
    }
}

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
pub fn follow<S: 'static>(handle: &AppHandle<S>, applied: u8, choice: ThemeChoice) -> u8 {
    let (now, apply) = apply_step(applied, choice);
    if apply {
        tracing::debug!(?choice, "the window's native appearance follows the choice");
        handle.set_color_scheme(scheme_of(choice));
    }
    now
}
