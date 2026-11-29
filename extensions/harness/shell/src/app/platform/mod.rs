//! What the shell does differently per operating system. `cfg(target_os)`
//! appears only here: each system has its own module with the same functions,
//! and a system without one does not compile.
//!
//! [`register_link_handler`] makes this build the handler of its brand and
//! channel's URL scheme; [`QUITS_WITH_LAST_WINDOW`] says whether closing the
//! last window ends the app; [`BINDS_MENU_KEYS`] whether the application
//! menu's keys are bound.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub(crate) use linux::{BINDS_MENU_KEYS, QUITS_WITH_LAST_WINDOW, register_link_handler};
#[cfg(target_os = "macos")]
pub(crate) use macos::{BINDS_MENU_KEYS, QUITS_WITH_LAST_WINDOW, register_link_handler};
#[cfg(target_os = "windows")]
pub(crate) use windows::{BINDS_MENU_KEYS, QUITS_WITH_LAST_WINDOW, register_link_handler};

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
compile_error!("the harness shell has no platform module for this operating system");
