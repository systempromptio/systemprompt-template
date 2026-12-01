//! NF-18: which display server the window talks to on Linux.
//!
//! winit takes Wayland whenever `WAYLAND_DISPLAY` is set. Under WSL the
//! Wayland window fails ("the display connection failed") while X11 through
//! the same WSLg session works, and a Wayland session without a cursor theme
//! draws no pointer shapes (NF-05) where X11 has its core cursors. So:
//!
//! - `HARNESS_DISPLAY=x11` or `=wayland` decides outright;
//! - else X11 when an X display exists and the session is WSL or has no cursor
//!   theme;
//! - else Wayland, and a Wayland start that fails is retried once over X11.
//!
//! The process environment is not changed in place (that is unsound once
//! threads run): X11 is reached by re-running this executable with the
//! Wayland variables removed, and this process exits with its status.

use std::process::Command;

const FORCE: &str = "HARNESS_DISPLAY";
// Why: Set on the re-run, so it never re-runs itself again.
const RELAUNCHED: &str = "HARNESS_DISPLAY_RELAUNCHED";
const WAYLAND_VARS: [&str; 2] = ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"];

/// What [`super::run`] did after a failed start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relaunch {
    Done(i32),
    NotTried,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Wayland,
    X11(&'static str),
}

// Why: The environment the decision reads, so it can be tested without one.
pub(super) struct DisplayEnv<'a> {
    pub forced: Option<&'a str>,
    pub wayland: bool,
    pub x11: bool,
    pub wsl: bool,
    pub cursor_theme: bool,
}

pub(super) fn decide(session: &DisplayEnv<'_>) -> Choice {
    if !session.wayland {
        return Choice::Wayland;
    }
    match session.forced {
        Some(value) if value.eq_ignore_ascii_case("wayland") => return Choice::Wayland,
        Some(value) if value.eq_ignore_ascii_case("x11") && session.x11 => {
            return Choice::X11("HARNESS_DISPLAY=x11");
        },
        _ => {},
    }
    if !session.x11 {
        return Choice::Wayland;
    }
    if session.wsl {
        return Choice::X11("WSL draws Wayland windows unreliably");
    }
    if !session.cursor_theme {
        return Choice::X11("no cursor theme for Wayland pointer shapes");
    }
    Choice::Wayland
}

fn set(key: &str) -> bool {
    std::env::var_os(key).is_some_and(|value| !value.is_empty())
}

pub(super) fn on_wayland() -> bool {
    cfg!(target_os = "linux") && WAYLAND_VARS.iter().any(|key| set(key))
}

fn relaunched() -> bool {
    set(RELAUNCHED)
}

fn relaunch_on_x11(reason: &str) -> Option<i32> {
    eprintln!("harness: opening the window over X11: {reason}");
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            eprintln!(
                "harness: the executable path could not be read, staying on Wayland: {error}"
            );
            return None;
        },
    };
    let mut command = Command::new(exe);
    command
        .args(std::env::args_os().skip(1))
        .env(RELAUNCHED, reason);
    for key in WAYLAND_VARS {
        command.env_remove(key);
    }
    match command.status() {
        Ok(status) => Some(status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!("harness: the X11 relaunch did not start, staying on Wayland: {error}");
            None
        },
    }
}

// Why: Before anything else in `main`: `Some(code)` when this process re-ran
// itself over X11 and must exit with `code`.
pub(super) fn choose() -> Option<i32> {
    if !on_wayland() || relaunched() {
        return None;
    }
    // Why: discard-ok: an unset or non-UTF-8 override is no override.
    let forced = std::env::var(FORCE).ok();
    let session = DisplayEnv {
        forced: forced.as_deref(),
        wayland: true,
        x11: set("DISPLAY"),
        wsl: set("WSL_DISTRO_NAME") || set("WSL_INTEROP"),
        cursor_theme: super::cursor::theme_found(),
    };
    match decide(&session) {
        Choice::Wayland => None,
        Choice::X11(reason) => relaunch_on_x11(reason),
    }
}

pub(super) fn report() {
    if !cfg!(target_os = "linux") {
        return;
    }
    match std::env::var(RELAUNCHED) {
        Ok(reason) => tracing::info!(%reason, "the window runs over X11"),
        Err(_) if on_wayland() => tracing::info!("the window runs over Wayland"),
        Err(_) => tracing::info!("the window runs over X11"),
    }
}

// Why: After `App::try_run` failed: one retry over X11 when Wayland was the one
// that failed and an X display exists.
pub(super) fn after_failure(error: &str) -> Relaunch {
    let display_failed =
        error.contains("display connection failed") || error.starts_with("event loop:");
    if !on_wayland() || relaunched() || !set("DISPLAY") || !display_failed {
        return Relaunch::NotTried;
    }
    tracing::warn!(%error, "the Wayland window failed; retrying over X11");
    relaunch_on_x11("the Wayland window failed").map_or(Relaunch::NotTried, Relaunch::Done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> DisplayEnv<'static> {
        DisplayEnv {
            forced: None,
            wayland: true,
            x11: true,
            wsl: false,
            cursor_theme: true,
        }
    }

    #[test]
    fn a_desktop_wayland_session_stays_on_wayland() {
        assert_eq!(decide(&session()), Choice::Wayland);
    }

    #[test]
    fn wsl_and_a_missing_cursor_theme_go_to_x11() {
        assert!(matches!(
            decide(&DisplayEnv {
                wsl: true,
                ..session()
            }),
            Choice::X11(_)
        ));
        assert!(matches!(
            decide(&DisplayEnv {
                cursor_theme: false,
                ..session()
            }),
            Choice::X11(_)
        ));
    }

    #[test]
    fn x11_needs_a_display_and_the_override_wins() {
        assert_eq!(
            decide(&DisplayEnv {
                wsl: true,
                x11: false,
                ..session()
            }),
            Choice::Wayland
        );
        assert_eq!(
            decide(&DisplayEnv {
                wsl: true,
                forced: Some("wayland"),
                ..session()
            }),
            Choice::Wayland
        );
        assert!(matches!(
            decide(&DisplayEnv {
                forced: Some("x11"),
                ..session()
            }),
            Choice::X11(_)
        ));
    }
}
