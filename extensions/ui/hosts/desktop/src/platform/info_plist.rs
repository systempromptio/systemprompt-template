//! The `Info.plist` of the macOS bundle, rendered from this build's
//! identity so the bundle and the binary inside it always name the same app,
//! version and URL scheme. `harness --info-plist` prints it for
//! `packaging/harness/macos/bundle.sh`; it is plain text on every system so
//! the bundle can be checked from any host.

use super::Identity;

pub const FLAG: &str = "--info-plist";
// Why: the bundle's executable, `Contents/MacOS/harness`.
const EXECUTABLE: &str = "harness";
// Why: the icon file `bundle.sh` copies into `Contents/Resources`.
const ICON_FILE: &str = "app.icns";
// Why: the oldest macOS the build runs on; `bundle.sh` builds with the same
// `MACOSX_DEPLOYMENT_TARGET`.
const MINIMUM_SYSTEM_VERSION: &str = "11.0";
const CATEGORY: &str = "public.app-category.developer-tools";

// Why: the text of a plist `<string>`: the three XML specials as entities.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[must_use]
pub fn render(identity: &Identity) -> String {
    let name = escape(identity.display_name);
    let id = escape(identity.app_id);
    let scheme = escape(identity.scheme);
    let version = escape(env!("CARGO_PKG_VERSION"));
    let mut out = String::from(concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" ",
        "\"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n",
        "<plist version=\"1.0\">\n<dict>\n",
    ));
    let strings = [
        ("CFBundleDevelopmentRegion", "en"),
        ("CFBundleDisplayName", name.as_str()),
        ("CFBundleName", name.as_str()),
        ("CFBundleExecutable", EXECUTABLE),
        ("CFBundleIdentifier", id.as_str()),
        ("CFBundleInfoDictionaryVersion", "6.0"),
        ("CFBundlePackageType", "APPL"),
        ("CFBundleShortVersionString", version.as_str()),
        ("CFBundleVersion", version.as_str()),
        ("CFBundleIconFile", ICON_FILE),
        ("LSApplicationCategoryType", CATEGORY),
        ("LSMinimumSystemVersion", MINIMUM_SYSTEM_VERSION),
    ];
    for (key, value) in strings {
        out.push_str(&format!("    <key>{key}</key>\n    <string>{value}</string>\n"));
    }
    out.push_str(&format!(
        concat!(
            "    <key>CFBundleURLTypes</key>\n    <array>\n        <dict>\n",
            "            <key>CFBundleURLName</key>\n            <string>{id}</string>\n",
            "            <key>CFBundleTypeRole</key>\n            <string>Viewer</string>\n",
            "            <key>CFBundleURLSchemes</key>\n            <array>\n",
            "                <string>{scheme}</string>\n            </array>\n",
            "        </dict>\n    </array>\n",
        ),
        id = id,
        scheme = scheme,
    ));
    for key in ["NSHighResolutionCapable", "NSSupportsAutomaticGraphicsSwitching"] {
        out.push_str(&format!("    <key>{key}</key>\n    <true/>\n"));
    }
    out.push_str("</dict>\n</plist>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plist_names_the_build_and_its_scheme() {
        let identity = super::super::HARNESS;
        let plist = render(&identity);
        assert!(plist.contains(&format!("<string>{}</string>", identity.app_id)));
        assert!(plist.contains(&format!("<string>{}</string>", identity.scheme)));
        assert!(plist.contains("<string>harness</string>"));
        assert!(plist.contains(&format!("<string>{}</string>", env!("CARGO_PKG_VERSION"))));
    }
}
