//! The binding library the phone apps load.
//!
//! One library carries two annotated surfaces: core's `systemprompt-mobile`
//! crate, re-exported whole as [`core`] (the app, sign-in, the session,
//! home, the six feature surfaces and the one error type), and this crate's
//! own namespace, which is where a fork exports its own Rust to Swift and
//! Kotlin without changing core. The binding generator reads both from the
//! built library and writes one Kotlin package and one Swift module for each.
//!
//! On Android this crate is linked into the Rune host
//! (`extensions/ui/hosts/android`), whose shared library is the one the app
//! loads: the shell and the Kotlin it reaches through this surface then hold
//! one copy of the shared state. [`phone`] is that meeting point: the
//! process's one app, the options the shell's one sign-in is opened with, the
//! platform services the activity
//! implements (the camera's pairing-code scan, dictation, the push token)
//! and the events it hands back (a notification's route among them).
//!
//! Each of core's feature slices is a Cargo feature of this crate of the same
//! name (all on by default), so a build that names fewer links less.
//! [`library_version`] is the version of this binding library, which is the
//! template's release, as distinct from the core version
//! `systemprompt_mobile::diagnostics` reports.
//!
//! On Android the library defines the JNI start-up entry the app's
//! `io.systemprompt.mobile.NativeLibrary` object declares
//! (`initialisePlatform(Context)`), with core's `android_initialiser!`. A fork
//! that moves that object renames the symbol here.

pub mod artifacts;
pub mod phone;

pub use systemprompt_mobile as core;

#[must_use]
#[uniffi::export]
pub fn library_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

uniffi::setup_scaffolding!();

// Why: core's crate is linked as an ordinary Rust library, and a linker keeps
// only what something refers to. This refers to its exported functions so the
// one library carries them.
systemprompt_mobile::uniffi_reexport_scaffolding!();

#[cfg(target_os = "android")]
systemprompt_mobile::android_initialiser!(
    Java_io_systemprompt_mobile_NativeLibrary_initialisePlatform
);
