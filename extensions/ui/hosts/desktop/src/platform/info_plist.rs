//! The `Info.plist` of the macOS bundle, rendered from this build's identity so
//! the bundle and the binary inside it always name the same app, version and
//! URL scheme.
//!
//! `harness --info-plist` prints it for `packaging/harness/macos/bundle.sh`; it
//! is plain text on every system so the bundle can be checked from any host.

use super::Identity;

pub const FLAG: &str = "--info-plist";
// Why: the bundle's executable, `Contents/MacOS/harness`.
pub const EXECUTABLE: &str = "harness";
// Why: the icon file `bundle.sh` copies into `Contents/Resources`.
pub const ICON_FILE: &str = "app.icns";
// Why: the oldest macOS the build runs on; `bundle.sh` builds with the same
// `MACOSX_DEPLOYMENT_TARGET` (its `MIN_MACOS`).
pub const MINIMUM_SYSTEM_VERSION: &str = "11.0";
pub const CATEGORY: &str = "public.app-category.developer-tools";

// Why: Whether the launch asks for the plist: the flag in first place only, so
// a value of the same spelling given to another flag is not read as it.
#[must_use]
pub fn requested(args: &[String]) -> bool {
    args.first().is_some_and(|first| first == FLAG)
}

// Why: the text of a plist `<string>`: the three XML specials as entities.
#[must_use]
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[must_use]
pub fn render(identity: &Identity) -> String {
    let name = escape(identity.display_name());
    let id = escape(identity.app_id());
    let scheme = escape(identity.scheme());
    let version = escape(identity.version());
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
        out.push_str(&format!(
            "    <key>{key}</key>\n    <string>{value}</string>\n"
        ));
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
    for key in [
        "NSHighResolutionCapable",
        "NSSupportsAutomaticGraphicsSwitching",
    ] {
        out.push_str(&format!("    <key>{key}</key>\n    <true/>\n"));
    }
    out.push_str("</dict>\n</plist>\n");
    out
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use systemprompt_harness_brand::{Brand, Channel};

    use super::*;

    fn canary() -> String {
        render(Identity::of(Brand::Systemprompt, Channel::Canary))
    }

    fn string<'a>(text: &'a str, key: &str) -> Option<&'a str> {
        let after = text.split_once(&format!("<key>{key}</key>"))?.1;
        after
            .trim_start()
            .strip_prefix("<string>")?
            .split_once("</string>")
            .map(|(value, _)| value)
    }

    fn is_true(text: &str, key: &str) -> bool {
        text.split_once(&format!("<key>{key}</key>"))
            .is_some_and(|(_, after)| after.trim_start().starts_with("<true/>"))
    }

    #[test]
    fn the_plist_carries_the_identity() {
        let identity = Identity::of(Brand::Systemprompt, Channel::Canary);
        let text = canary();
        assert_eq!(string(&text, "CFBundleIdentifier"), Some(identity.app_id()));
        assert_eq!(string(&text, "CFBundleName"), Some(identity.display_name()));
        assert_eq!(
            string(&text, "CFBundleDisplayName"),
            Some(identity.display_name())
        );
        assert_eq!(
            string(&text, "CFBundleShortVersionString"),
            Some(identity.version())
        );
        assert_eq!(string(&text, "CFBundleVersion"), Some(identity.version()));
        assert_eq!(string(&text, "CFBundleExecutable"), Some(EXECUTABLE));
        assert_eq!(string(&text, "CFBundlePackageType"), Some("APPL"));
    }

    #[test]
    fn the_build_renders_its_own_identity() {
        let identity = systemprompt_harness_brand::identity();
        let text = render(identity);
        assert_eq!(string(&text, "CFBundleIdentifier"), Some(identity.app_id()));
        assert_eq!(string(&text, "CFBundleURLName"), Some(identity.app_id()));
    }

    #[test]
    fn the_plist_declares_the_url_scheme() {
        let identity = Identity::of(Brand::Systemprompt, Channel::Canary);
        let text = canary();
        assert_eq!(string(&text, "CFBundleURLName"), Some(identity.app_id()));
        assert_eq!(string(&text, "CFBundleTypeRole"), Some("Viewer"));
        let expected = format!(
            "<array>\n                <string>{}</string>",
            identity.scheme()
        );
        let schemes = text
            .split_once("<key>CFBundleURLSchemes</key>")
            .map(|(_, after)| after);
        assert!(
            schemes.is_some_and(|after| after.trim_start().starts_with(&expected)),
            "{text}"
        );
    }

    #[test]
    fn the_plist_names_the_icon_the_system_and_the_category() {
        let text = canary();
        assert_eq!(string(&text, "CFBundleIconFile"), Some(ICON_FILE));
        assert_eq!(
            string(&text, "LSMinimumSystemVersion"),
            Some(MINIMUM_SYSTEM_VERSION)
        );
        assert_eq!(string(&text, "LSApplicationCategoryType"), Some(CATEGORY));
        assert!(is_true(&text, "NSHighResolutionCapable"));
        assert!(is_true(&text, "NSSupportsAutomaticGraphicsSwitching"));
    }

    #[test]
    fn the_plist_is_one_well_formed_dictionary() {
        for (brand, channel) in Identity::ALL {
            let text = render(Identity::of(brand, channel));
            assert!(
                text.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist")
            );
            assert!(text.ends_with("</dict>\n</plist>\n"));
            for (open, close) in [
                ("<key>", "</key>"),
                ("<dict>", "</dict>"),
                ("<array>", "</array>"),
            ] {
                assert_eq!(
                    text.matches(open).count(),
                    text.matches(close).count(),
                    "{open}"
                );
            }
            assert_eq!(text.matches("<key>CFBundleIdentifier</key>").count(), 1);
        }
    }

    #[test]
    fn markup_in_a_value_is_escaped() {
        assert_eq!(escape("A & B <Dev>"), "A &amp; B &lt;Dev&gt;");
        assert_eq!(escape("x<y>&z"), "x&lt;y&gt;&amp;z");
    }

    #[test]
    fn only_the_flag_in_first_place_asks_for_the_plist() {
        let ask = |args: &[&str]| {
            requested(&args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>())
        };
        assert!(ask(&[FLAG]));
        assert!(!ask(&[]));
        assert!(!ask(&["run", FLAG]));
    }

    #[test]
    fn the_bundle_script_builds_for_the_plist_minimum_system() -> Result<(), std::io::Error> {
        let script = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../packaging/harness/macos/bundle.sh");
        let text = std::fs::read_to_string(script)?;
        let declared = text
            .lines()
            .find_map(|line| line.strip_prefix("MIN_MACOS=\""))
            .and_then(|rest| rest.strip_suffix('"'));
        assert_eq!(declared, Some(MINIMUM_SYSTEM_VERSION));
        Ok(())
    }
}
