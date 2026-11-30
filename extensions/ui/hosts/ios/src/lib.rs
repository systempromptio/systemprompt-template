//! iOS host: a Rune runtime on a UIKit view's Metal layer, with touch, the
//! on-screen keyboard and VoiceOver bridged from the Swift shell.
//!
//! The Swift shell (`extensions/ui/spikes/ios`) owns the `UIView`, its
//! `CAMetalLayer`, the display link, the text responders and the
//! `UIAccessibility` elements; this crate owns the Rune runtime and answers
//! the shell through the C ABI in `abi` (declared for Swift in
//! `spikes/ios/RuneSpike/RuneHost.h`). `host::mount` puts any Rune app state
//! and view on a layer; the spike view is one such app, and the phone shell
//! mounts the same way from its own entry.
//!
//! `text`, `focus` and `a11y` work on a plain `Runtime`, so they build and
//! are tested on every target; `host` and `abi` need the Metal layer and
//! build on Apple targets only.

pub mod a11y;
#[cfg(target_vendor = "apple")]
pub mod abi;
#[cfg(target_vendor = "apple")]
mod abi_out;
#[cfg(target_vendor = "apple")]
mod abi_text;
pub mod focus;
pub mod haptics;
#[cfg(target_vendor = "apple")]
pub mod host;
#[cfg(target_vendor = "apple")]
pub mod phone;
pub mod spike;
#[cfg(test)]
mod tests;
pub mod text;
