//! Embeds the Windows resources (the icon and the version block) when building
//! for Windows and the icon file is present.

use std::env;
use std::path::PathBuf;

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

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={RESOURCE}");
    println!("cargo:rerun-if-changed={ICON}");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_default();
    if !manifest.join(ICON).is_file() {
        println!(
            "cargo:warning={ICON} is missing; building without the icon and the version resource"
        );
        return;
    }
    if embed_resource::compile(RESOURCE, VERSION_MACROS)
        .manifest_optional()
        .is_err()
    {
        println!("cargo:warning=the Windows icon and version resources were not embedded");
    }
}
