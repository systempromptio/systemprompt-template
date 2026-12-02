//! Tests for the Linux desktop entry: its escaping, its executable and the
//! system entry it defers to.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use systemprompt_harness_brand::{Brand, Channel, Identity};

use super::*;

const ENTRY: DesktopEntry<'static> = DesktopEntry {
    name: "systemprompt Harness Canary",
    app_id: "io.systemprompt.harness.canary",
    scheme: "sp-harness-canary",
    executable: "/opt/harness/bin/harness",
};

const MOUNTED: &str = "/tmp/.mount_harnessX/usr/bin/harness";

fn line<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
}

fn os(value: &str) -> &OsStr {
    OsStr::new(value)
}

fn chosen(
    current: &str,
    image: Option<&OsStr>,
    dir: Option<&OsStr>,
) -> Result<PathBuf, EntryError> {
    choose_executable(Path::new(current), image, dir)
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("harness-entry-{name}-{}", std::process::id()));
    // Why: discard-ok: a directory left by an earlier run is cleared, a missing one
    // is fine.
    drop(std::fs::remove_dir_all(&dir));
    dir
}

#[test]
fn entry_names_the_app_its_scheme_and_its_window_class() {
    let text = ENTRY.render();
    assert!(text.contains("[Desktop Entry]\n"));
    assert_eq!(line(&text, "Type"), Some("Application"));
    assert_eq!(line(&text, "Name"), Some("systemprompt Harness Canary"));
    assert_eq!(line(&text, "Exec"), Some("\"/opt/harness/bin/harness\" %u"));
    assert_eq!(line(&text, "Icon"), Some("io.systemprompt.harness.canary"));
    assert_eq!(
        line(&text, "StartupWMClass"),
        Some("io.systemprompt.harness.canary")
    );
    assert_eq!(
        line(&text, "MimeType"),
        Some("x-scheme-handler/sp-harness-canary;")
    );
    assert!(!text.contains('@'));
}

#[test]
fn every_build_renders_its_own_identity() {
    for (brand, channel) in Identity::ALL {
        let identity = Identity::of(brand, channel);
        let entry = DesktopEntry::of(identity, "/opt/my app/harness");
        assert!(entry.validate().is_ok());
        let text = entry.render();
        assert_eq!(line(&text, "Name"), Some(identity.display_name()));
        assert_eq!(line(&text, "Exec"), Some("\"/opt/my app/harness\" %u"));
        assert_eq!(
            line(&text, "MimeType").map(str::to_owned),
            Some(format!("x-scheme-handler/{};", identity.scheme()))
        );
    }
    let dev = DesktopEntry::of(Identity::of(Brand::Systemprompt, Channel::Dev), "/x");
    assert_eq!(dev.app_id.rsplit('.').next(), Some("dev"));
}

#[test]
fn executable_with_reserved_characters_is_quoted_and_escaped() {
    let entry = DesktopEntry {
        executable: "/home/a b/$x`y\"z\\w/100%/harness",
        ..ENTRY
    };
    assert_eq!(
        line(&entry.render(), "Exec"),
        Some("\"/home/a b/\\\\$x\\\\`y\\\\\"z\\\\\\\\w/100%%/harness\" %u"),
    );
}

#[test]
fn a_placeholder_spelled_inside_a_value_is_not_filled() {
    let entry = DesktopEntry {
        executable: "/srv/@SCHEME@/harness",
        ..ENTRY
    };
    assert_eq!(
        line(&entry.render(), "Exec"),
        Some("\"/srv/@SCHEME@/harness\" %u")
    );
}

#[test]
fn argument_quoting_follows_the_exec_key_rules() {
    assert_eq!(quote_argument("plain"), "\"plain\"");
    assert_eq!(quote_argument("a\"b"), "\"a\\\"b\"");
    assert_eq!(quote_argument("$`\\"), "\"\\$\\`\\\\\"");
    assert_eq!(quote_argument("50%"), "\"50%%\"");
}

#[test]
fn string_escaping_covers_backslash_and_control_characters() {
    assert_eq!(escape_string("a\\b"), "a\\\\b");
    assert_eq!(escape_string("a\nb\tc\rd"), "a\\nb\\tc\\rd");
    assert_eq!(escape_string("plain"), "plain");
}

#[test]
fn entry_and_icon_live_under_the_data_directory_by_app_id() {
    let data = Path::new("/home/u/.local/share");
    assert_eq!(
        ENTRY.entry_path(data),
        data.join("applications/io.systemprompt.harness.canary.desktop")
    );
    assert_eq!(
        ENTRY.icon_path(data),
        data.join("icons/hicolor/256x256/apps/io.systemprompt.harness.canary.png")
    );
    assert_eq!(applications_dir(data), data.join("applications"));
}

#[test]
fn xdg_mime_is_asked_then_told_the_scheme_handler() {
    assert_eq!(XDG_MIME, "xdg-mime");
    assert_eq!(
        ENTRY.query_arguments(),
        ["query", "default", "x-scheme-handler/sp-harness-canary"].map(str::to_owned)
    );
    assert_eq!(
        ENTRY.default_arguments(),
        [
            "default",
            "io.systemprompt.harness.canary.desktop",
            "x-scheme-handler/sp-harness-canary"
        ]
        .map(str::to_owned)
    );
}

#[test]
fn the_scheme_is_claimed_only_when_no_handler_is_set() {
    assert_eq!(ENTRY.handler_decision(Some("")), HandlerDecision::Claim);
    assert_eq!(ENTRY.handler_decision(Some("\n")), HandlerDecision::Claim);
    assert_eq!(
        ENTRY.handler_decision(Some("io.systemprompt.harness.canary.desktop\n")),
        HandlerDecision::AlreadyHandler
    );
    assert_eq!(
        ENTRY.handler_decision(Some("org.example.browser.desktop\n")),
        HandlerDecision::OtherHandler
    );
    assert_eq!(ENTRY.handler_decision(None), HandlerDecision::Unknown);
}

#[test]
fn the_image_is_named_when_the_executable_runs_from_it() -> Result<(), EntryError> {
    let path = chosen(
        MOUNTED,
        Some(os("/home/u/Harness.AppImage")),
        Some(os("/tmp/.mount_harnessX")),
    )?;
    assert_eq!(path, Path::new("/home/u/Harness.AppImage"));
    let other = chosen(
        "/opt/harness/bin/harness",
        Some(os("/home/u/Other.AppImage")),
        Some(os("/tmp/.mount_otherY")),
    )?;
    assert_eq!(other, Path::new("/opt/harness/bin/harness"));
    for (image, dir) in [
        (Some(os("")), Some(os("/tmp/.mount_harnessX"))),
        (
            Some(os("Harness.AppImage")),
            Some(os("/tmp/.mount_harnessX")),
        ),
        (Some(os("/home/u/Harness.AppImage")), Some(os(""))),
        (Some(os("/home/u/Harness.AppImage")), Some(os("/"))),
        (
            Some(os("/home/u/Harness.AppImage")),
            Some(os("tmp/.mount_harnessX")),
        ),
        (Some(os("/home/u/Harness.AppImage")), None),
        (None, Some(os("/tmp/.mount_harnessX"))),
        (None, None),
    ] {
        assert_eq!(chosen(MOUNTED, image, dir)?, Path::new(MOUNTED));
    }
    Ok(())
}

#[test]
fn a_deleted_executable_is_refused() {
    let result = chosen("/opt/harness/bin/harness (deleted)", None, None);
    assert!(matches!(result, Err(EntryError::DeletedExecutable(_))));
}

#[test]
fn system_data_directories_default_and_drop_relative_entries() {
    let default = [
        PathBuf::from("/usr/local/share"),
        PathBuf::from("/usr/share"),
    ];
    assert_eq!(system_data_dirs(None), default);
    assert_eq!(system_data_dirs(Some(os(""))), default);
    assert_eq!(
        system_data_dirs(Some(os("/opt/share:relative::/usr/share"))),
        [PathBuf::from("/opt/share"), PathBuf::from("/usr/share")]
    );
}

#[test]
fn a_system_entry_of_the_same_name_is_found() {
    let data = Path::new("/home/u/.local/share");
    let dirs = system_data_dirs(None);
    let installed = Path::new("/usr/share/applications/io.systemprompt.harness.canary.desktop");
    assert_eq!(
        ENTRY.system_entry(data, &dirs, |path| path == installed),
        Some(installed.to_path_buf())
    );
    assert_eq!(ENTRY.system_entry(data, &dirs, |_| false), None);
    assert_eq!(
        ENTRY.system_entry(data, &[data.to_path_buf()], |_| true),
        None
    );
}

#[test]
fn schemes_follow_rfc_3986() {
    for scheme in ["sp-harness", "sp-harness-dev", "a", "x+y.z-1"] {
        assert!(validate_scheme(scheme).is_ok(), "{scheme}");
    }
    for scheme in ["", "1sp", "-sp", "sp/x", "sp;x", "sp x", "sp:", "sp\u{e9}"] {
        assert!(
            matches!(validate_scheme(scheme), Err(EntryError::InvalidScheme(_))),
            "{scheme}"
        );
    }
}

#[test]
fn app_ids_are_reverse_dns_names() {
    for app_id in [
        "io.systemprompt.harness",
        "io.systemprompt.harness.dev",
        "a_b-c.d",
    ] {
        assert!(validate_app_id(app_id).is_ok(), "{app_id}");
    }
    for app_id in ["", ".io", "io.", "io..x", "../x", "io/x", "io x", "io;x"] {
        assert!(
            matches!(validate_app_id(app_id), Err(EntryError::InvalidAppId(_))),
            "{app_id}"
        );
    }
    let bad = DesktopEntry {
        app_id: "../escape",
        ..ENTRY
    };
    assert!(bad.validate().is_err());
    assert!(ENTRY.validate().is_ok());
}

#[test]
fn a_file_is_written_once_and_its_parent_is_created() -> std::io::Result<()> {
    let root = scratch("write");
    let path = ENTRY.entry_path(&root);
    assert!(write_if_changed(&path, b"one")?);
    assert_eq!(std::fs::read(&path)?, b"one");
    assert!(!write_if_changed(&path, b"one")?);
    assert!(write_if_changed(&path, b"two")?);
    assert_eq!(std::fs::read(&path)?, b"two");
    let names: Vec<_> = std::fs::read_dir(applications_dir(&root))?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<Result<_, _>>()?;
    assert_eq!(
        names,
        [OsStr::new("io.systemprompt.harness.canary.desktop")]
    );
    std::fs::remove_dir_all(&root)
}
