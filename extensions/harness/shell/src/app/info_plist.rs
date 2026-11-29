//! The `Info.plist` of the macOS bundle, rendered from the build's identity
//! so the bundle and the binary inside it always name the same app, version
//! and URL scheme.
//!
//! `harness --info-plist` prints it for
//! `packaging/harness/macos/bundle.sh`.

use std::fmt;
use std::io::Write as _;
use std::process::ExitCode;

use systemprompt_harness_brand::Identity;

pub const FLAG: &str = "--info-plist";
// Why: The bundle's executable, `Contents/MacOS/harness`.
pub const EXECUTABLE: &str = "harness";
// Why: The icon file the bundle copies into `Contents/Resources`.
pub const ICON_FILE: &str = "app.icns";
// Why: The oldest macOS the build runs on; `bundle.sh` builds with the same
// `MACOSX_DEPLOYMENT_TARGET`.
pub const MINIMUM_SYSTEM_VERSION: &str = "11.0";
pub const CATEGORY: &str = "public.app-category.developer-tools";

/// What the plist says about one (brand, channel) build.
#[derive(Clone, Copy, Debug)]
pub struct InfoPlist<'a> {
    pub display_name: &'a str,
    pub app_id: &'a str,
    pub scheme: &'a str,
    pub version: &'a str,
}

impl InfoPlist<'static> {
    #[must_use]
    pub const fn of(identity: &Identity) -> Self {
        Self {
            display_name: identity.display_name(),
            app_id: identity.app_id(),
            scheme: identity.scheme(),
            version: identity.version(),
        }
    }
}

impl fmt::Display for InfoPlist<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = escape(self.display_name);
        let id = escape(self.app_id);
        let version = escape(self.version);
        f.write_str(concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" ",
            "\"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n",
            "<plist version=\"1.0\">\n<dict>\n",
        ))?;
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
            writeln!(f, "    <key>{key}</key>\n    <string>{value}</string>")?;
        }
        writeln!(
            f,
            concat!(
                "    <key>CFBundleURLTypes</key>\n    <array>\n        <dict>\n",
                "            <key>CFBundleURLName</key>\n            <string>{id}</string>\n",
                "            <key>CFBundleTypeRole</key>\n            <string>Viewer</string>\n",
                "            <key>CFBundleURLSchemes</key>\n            <array>\n",
                "                <string>{scheme}</string>\n            </array>\n",
                "        </dict>\n    </array>",
            ),
            id = id,
            scheme = escape(self.scheme),
        )?;
        for key in [
            "NSHighResolutionCapable",
            "NSSupportsAutomaticGraphicsSwitching",
        ] {
            writeln!(f, "    <key>{key}</key>\n    <true/>")?;
        }
        f.write_str("</dict>\n</plist>\n")
    }
}

// Why: The text of a plist `<string>`: `&`, `<` and `>` as entities.
#[must_use]
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[must_use]
pub fn requested(args: &[String]) -> bool {
    args.first().is_some_and(|first| first == FLAG)
}

pub fn print(identity: &Identity) -> ExitCode {
    let mut out = std::io::stdout().lock();
    match write!(out, "{}", InfoPlist::of(identity)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
