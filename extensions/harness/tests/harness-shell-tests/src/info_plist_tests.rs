//! The bundle's `Info.plist`: the identity's keys, the URL type, the fixed
//! keys, the escaping, and the deployment target `bundle.sh` builds with.

use std::path::Path;

use systemprompt_harness_shell::app::info_plist::{self, InfoPlist};

use crate::TestResult;

const PLIST: InfoPlist<'static> = InfoPlist {
    display_name: "systemprompt Harness Canary",
    app_id: "io.systemprompt.harness.canary",
    scheme: "sp-harness-canary",
    version: "0.70.0",
};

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
    let text = PLIST.to_string();
    assert_eq!(
        string(&text, "CFBundleIdentifier"),
        Some("io.systemprompt.harness.canary")
    );
    assert_eq!(
        string(&text, "CFBundleName"),
        Some("systemprompt Harness Canary")
    );
    assert_eq!(
        string(&text, "CFBundleDisplayName"),
        Some("systemprompt Harness Canary")
    );
    assert_eq!(string(&text, "CFBundleShortVersionString"), Some("0.70.0"));
    assert_eq!(string(&text, "CFBundleVersion"), Some("0.70.0"));
    assert_eq!(
        string(&text, "CFBundleExecutable"),
        Some(info_plist::EXECUTABLE)
    );
    assert_eq!(string(&text, "CFBundlePackageType"), Some("APPL"));
}

#[test]
fn the_plist_declares_the_url_scheme() {
    let text = PLIST.to_string();
    assert_eq!(
        string(&text, "CFBundleURLName"),
        Some("io.systemprompt.harness.canary")
    );
    assert_eq!(string(&text, "CFBundleTypeRole"), Some("Viewer"));
    let schemes = text
        .split_once("<key>CFBundleURLSchemes</key>")
        .map(|(_, after)| after);
    assert!(
        schemes.is_some_and(|after| after
            .trim_start()
            .starts_with("<array>\n                <string>sp-harness-canary</string>")),
        "{text}"
    );
}

#[test]
fn the_plist_names_the_icon_the_system_and_the_category() {
    let text = PLIST.to_string();
    assert_eq!(
        string(&text, "CFBundleIconFile"),
        Some(info_plist::ICON_FILE)
    );
    assert_eq!(
        string(&text, "LSMinimumSystemVersion"),
        Some(info_plist::MINIMUM_SYSTEM_VERSION)
    );
    assert_eq!(
        string(&text, "LSApplicationCategoryType"),
        Some(info_plist::CATEGORY)
    );
    assert!(is_true(&text, "NSHighResolutionCapable"));
    assert!(is_true(&text, "NSSupportsAutomaticGraphicsSwitching"));
}

#[test]
fn the_plist_is_one_well_formed_dictionary() {
    let text = PLIST.to_string();
    assert!(text.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist"));
    assert!(text.ends_with("</dict>\n</plist>\n"));
    assert_eq!(
        text.matches("<key>").count(),
        text.matches("</key>").count()
    );
    assert_eq!(
        text.matches("<dict>").count(),
        text.matches("</dict>").count()
    );
    assert_eq!(
        text.matches("<array>").count(),
        text.matches("</array>").count()
    );
    assert_eq!(text.matches("<key>CFBundleIdentifier</key>").count(), 1);
}

#[test]
fn markup_in_a_value_is_escaped() {
    let plist = InfoPlist {
        display_name: "A & B <Dev>",
        ..PLIST
    };
    let text = plist.to_string();
    assert_eq!(string(&text, "CFBundleName"), Some("A &amp; B &lt;Dev&gt;"));
    assert_eq!(info_plist::escape("x<y>&z"), "x&lt;y&gt;&amp;z");
}

#[test]
fn only_the_flag_in_first_place_asks_for_the_plist() {
    let ask = |args: &[&str]| {
        info_plist::requested(&args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>())
    };
    assert!(ask(&[info_plist::FLAG]));
    assert!(!ask(&[]));
    assert!(!ask(&["run", info_plist::FLAG]));
}

#[test]
fn the_bundle_script_builds_for_the_plist_minimum_system() -> TestResult {
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../packaging/harness/macos/bundle.sh");
    let text = std::fs::read_to_string(script)?;
    let declared = text
        .lines()
        .find_map(|line| line.strip_prefix("MIN_MACOS=\""))
        .and_then(|rest| rest.strip_suffix('"'));
    assert_eq!(declared, Some(info_plist::MINIMUM_SYSTEM_VERSION));
    Ok(())
}
