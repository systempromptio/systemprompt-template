//! iOS host: a Rune runtime on a `UIKit` view's Metal layer, with touch, the
//! on-screen keyboard and `VoiceOver` bridged from the Swift shell.
//!
//! The Swift shell (the iOS app, `extensions/mobile/ios`) owns the `UIView`,
//! its `CAMetalLayer`, the display link, the text responders and the
//! `UIAccessibility` elements; this crate owns the Rune runtime and answers
//! the shell through the C ABI in `abi` (declared for Swift in
//! `extensions/mobile/ios/Rune/RuneHost.h`). `host::mount` puts any Rune app
//! state and view on a layer: the phone shell (`phone`) is the app, and the
//! gate spike's view (`spike`, behind the `-spike` launch argument) mounts
//! the same way.
//!
//! `text`, `focus`, `a11y` and `keyboard` work without a layer, so they
//! build and are tested on every target; `host` and `abi` need the Metal
//! layer and build on Apple targets only.
// Why: the Swift shell reaches this crate only through a C ABI: `extern "C"`
// entry points with `#[unsafe(no_mangle)]` reading the shell's raw pointers,
// an FFI boundary Rust cannot express safely. Each block names its SAFETY.
#![cfg_attr(
    target_vendor = "apple",
    expect(unsafe_code, reason = "the Swift shell's C ABI is an FFI boundary")
)]

pub mod a11y;
#[cfg(target_vendor = "apple")]
pub mod abi;
#[cfg(target_vendor = "apple")]
mod abi_out;
#[cfg(target_vendor = "apple")]
mod abi_phone;
#[cfg(target_vendor = "apple")]
mod abi_text;
#[cfg(target_vendor = "apple")]
pub mod bridge;
#[cfg(all(test, target_vendor = "apple"))]
mod bridge_tests;
#[cfg(test)]
mod device_tests;
#[cfg(target_vendor = "apple")]
mod facts;
#[cfg(target_vendor = "apple")]
pub mod files;
pub mod focus;
pub mod haptics;
#[cfg(target_vendor = "apple")]
pub mod host;
pub mod keyboard;
#[cfg(test)]
mod keyboard_tests;
pub mod pane;
#[cfg(target_vendor = "apple")]
pub mod phone;
pub mod spike;
#[cfg(test)]
mod tests;
pub mod text;
