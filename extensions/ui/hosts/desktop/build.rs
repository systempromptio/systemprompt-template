//! Embeds the Windows resources of the `harness` binary: icon resource 1 (the
//! window class, the taskbar, Alt+Tab, Explorer and the Start-menu shortcut
//! all show it) and the version block. Other systems embed nothing here: macOS
//! takes the icon from the bundle (`packaging/harness/macos/bundle.sh`) and
//! Linux from the desktop entry and `rune::set_app_icon`.

use std::env;

const RESOURCE: &str = "resources/windows/harness.rc";
const ICON: &str = "assets/icons/icon.ico";

// Why: the version reaches the resource script as preprocessor macros, the
// dotted form for the strings and the three numbers for the fixed block; none
// of them needs quoting on a resource compiler's command line.
const VERSION_MACROS: [&str; 4] = [
    concat!("HARNESS_VERSION=", env!("CARGO_PKG_VERSION")),
    concat!("HARNESS_VERSION_MAJOR=", env!("CARGO_PKG_VERSION_MAJOR")),
    concat!("HARNESS_VERSION_MINOR=", env!("CARGO_PKG_VERSION_MINOR")),
    concat!("HARNESS_VERSION_PATCH=", env!("CARGO_PKG_VERSION_PATCH")),
];

// Why: Windows reserves 1 MiB for a program's main thread where macOS and
// Linux give 8 MiB, and Rune's winit event loop, and with it every layout
// and draw pass, must run on the main thread: macOS refuses an event loop
// elsewhere and Rune exposes no other-thread start. A debug build's first
// layout of the live window passes 1 MiB, so the `harness` binary asks the
// linker for the same 8 MiB reserve the other two systems give. This is the
// linker flag, chosen because the event loop cannot leave the main thread.
const MAIN_STACK_BYTES: u32 = 8 * 1024 * 1024;

fn main_thread_stack() {
    let flag = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        format!("/STACK:{MAIN_STACK_BYTES}")
    } else {
        format!("-Wl,--stack,{MAIN_STACK_BYTES}")
    };
    println!("cargo:rustc-link-arg-bin=harness={flag}");
}

#[expect(clippy::panic, reason = "a build-time invariant")]
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={RESOURCE}");
    println!("cargo:rerun-if-changed={ICON}");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    main_thread_stack();
    // Why: a Windows binary without icon resource 1 shows the default window
    // icon on the taskbar and the shortcut, so a failed embed fails the build.
    if let Err(error) = embed_resource::compile(RESOURCE, VERSION_MACROS).manifest_optional() {
        panic!("the Windows icon and version resources were not embedded: {error}");
    }
}
