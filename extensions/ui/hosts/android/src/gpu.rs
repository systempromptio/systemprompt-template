//! The GPU adapter the Android host asks Rune for.
//!
//! Rune makes one wgpu instance on every backend (Vulkan and GLES on Android)
//! and picks the adapter itself; the one input it reads is
//! `WGPU_ADAPTER_NAME`, which pins the first usable adapter whose name holds
//! the value. It offers no backend switch on Android (`App::gpu_backend` is
//! macOS only). By default the host keeps Rune's pick; the system property
//! `debug.systemprompt.ui.gpu` pins another adapter by name (`gles` for the
//! emulator's GLES translator), and the choice and Rune's pick are logged.
//!
//! The debug build's crash on the emulator is not fixed here: it came from
//! wgpu's `InstanceFlags::DEBUG`, which debug assertions turn on, and
//! `build.sh` builds wgpu-types without them. Pinning GLES does not help on
//! the emulator at the pin: its GLES adapter has no compute, and Rune asks for
//! `Limits::downlevel_defaults()` at least, so no device is made.

/// The system property that overrides the choice (`adb shell setprop`).
pub const PROPERTY: &str = "debug.systemprompt.ui.gpu";
/// The part of the emulator's GLES adapter name that no Vulkan adapter has.
pub const EMULATOR_GLES: &str = "OpenGL ES";

/// Which adapter to ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    /// Rune's own pick.
    Auto,
    /// Pin the first usable adapter whose name holds this text.
    Adapter(String),
}

/// The choice for the override property's value, if it is set.
pub fn choose(requested: Option<&str>) -> Choice {
    match requested.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("auto") => Choice::Auto,
        Some("gles") => Choice::Adapter(EMULATOR_GLES.to_owned()),
        Some(name) => Choice::Adapter(name.to_owned()),
    }
}

/// Reads the property, sets Rune's inputs and logs the choice. Runs from
/// `start`, inside `nativeInit`, before Rune makes its GPU instance.
pub fn apply() {
    #[cfg(target_os = "android")]
    android::apply();
}

#[cfg(target_os = "android")]
mod android {
    use std::ffi::{CStr, c_char, c_int};

    use super::{Choice, PROPERTY, choose};

    /// `PROP_VALUE_MAX` in bionic's `sys/system_properties.h`.
    const VALUE_MAX: usize = 92;

    unsafe extern "C" {
        fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
    }

    fn property(name: &CStr) -> Option<String> {
        let mut value = [0 as c_char; VALUE_MAX];
        // SAFETY: `name` is NUL-terminated and bionic writes at most
        // PROP_VALUE_MAX bytes, the NUL included, into `value`.
        let len = unsafe { __system_property_get(name.as_ptr(), value.as_mut_ptr()) };
        if len <= 0 {
            return None;
        }
        // SAFETY: the call above NUL-terminated `value`.
        let text = unsafe { CStr::from_ptr(value.as_ptr()) };
        Some(text.to_string_lossy().into_owned())
    }

    pub(super) fn apply() {
        let requested = property(c"debug.systemprompt.ui.gpu");
        let choice = choose(requested.as_deref());
        eprintln!(
            "systemprompt-ui: gpu {choice:?} (debug native {}, {PROPERTY} {requested:?})",
            cfg!(debug_assertions)
        );
        // SAFETY: this runs on the UI thread inside nativeInit, before Rune
        // makes its GPU instance and before any thread of ours or Rune's reads
        // the environment; Rune's only other thread then is its logcat pipe
        // reader, which does not.
        unsafe {
            std::env::set_var("RUNE_GPU_LOG", "1");
            if let Choice::Adapter(name) = &choice {
                std::env::set_var("WGPU_ADAPTER_NAME", name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_the_property_rune_picks() {
        assert_eq!(choose(None), Choice::Auto);
        assert_eq!(choose(Some(" ")), Choice::Auto);
        assert_eq!(choose(Some("auto")), Choice::Auto);
    }

    #[test]
    fn the_property_pins_an_adapter_by_name() {
        assert_eq!(
            choose(Some("gles")),
            Choice::Adapter(EMULATOR_GLES.to_owned())
        );
        assert_eq!(
            choose(Some(" Adreno ")),
            Choice::Adapter("Adreno".to_owned())
        );
    }
}
