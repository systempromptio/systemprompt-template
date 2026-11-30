//! The GPU adapter the Android host asks Rune for.
//!
//! Rune makes one wgpu instance on every backend (Vulkan and GLES on Android)
//! and picks the adapter itself; the one input it reads is
//! `WGPU_ADAPTER_NAME`, which pins the first usable adapter whose name holds
//! the value. It offers no backend switch on Android (`App::gpu_backend` is
//! macOS only). So the host chooses by setting that variable before the
//! first surface is made.
//!
//! Why the emulator needs it: a debug native build has debug assertions on,
//! wgpu's default instance flags then include `InstanceFlags::DEBUG`, wgpu-hal
//! enables `VK_EXT_debug_utils` and names every object, and the emulator's
//! Vulkan driver (`vulkan.ranchu.so`) crashes in
//! `vkSetDebugUtilsObjectNameEXT`. A debug build on an emulator therefore
//! takes the GLES translator; a release build, and any build on a device,
//! keeps Rune's own pick. The system property `debug.systemprompt.ui.gpu`
//! overrides both: `auto` for Rune's pick, `gles` for the emulator's GLES
//! adapter, anything else as an adapter name.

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

/// The choice for a build (`debug_native`: debug assertions on), on an
/// emulator or not, with the override property's value if it is set.
pub fn choose(debug_native: bool, emulator: bool, requested: Option<&str>) -> Choice {
    match requested.map(str::trim).filter(|value| !value.is_empty()) {
        Some("auto") => Choice::Auto,
        Some("gles") => Choice::Adapter(EMULATOR_GLES.to_owned()),
        Some(name) => Choice::Adapter(name.to_owned()),
        None if debug_native && emulator => Choice::Adapter(EMULATOR_GLES.to_owned()),
        None => Choice::Auto,
    }
}

/// Reads the device, sets Rune's inputs and logs the choice. Runs from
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
        let emulator = [c"ro.boot.qemu", c"ro.kernel.qemu"]
            .into_iter()
            .any(|name| property(name).as_deref() == Some("1"));
        let requested = property(c"debug.systemprompt.ui.gpu");
        let debug_native = cfg!(debug_assertions);
        let choice = choose(debug_native, emulator, requested.as_deref());
        eprintln!(
            "systemprompt-ui: gpu {choice:?} (debug native {debug_native}, emulator {emulator}, {PROPERTY} {requested:?})"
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
    fn a_debug_build_on_an_emulator_takes_gles() {
        assert_eq!(
            choose(true, true, None),
            Choice::Adapter(EMULATOR_GLES.to_owned())
        );
    }

    #[test]
    fn release_and_devices_keep_runes_pick() {
        assert_eq!(choose(false, true, None), Choice::Auto);
        assert_eq!(choose(true, false, None), Choice::Auto);
        assert_eq!(choose(false, false, Some("")), Choice::Auto);
    }

    #[test]
    fn the_property_overrides_the_build() {
        assert_eq!(choose(true, true, Some("auto")), Choice::Auto);
        assert_eq!(
            choose(false, false, Some("gles")),
            Choice::Adapter(EMULATOR_GLES.to_owned())
        );
        assert_eq!(
            choose(false, false, Some(" Adreno ")),
            Choice::Adapter("Adreno".to_owned())
        );
    }
}
