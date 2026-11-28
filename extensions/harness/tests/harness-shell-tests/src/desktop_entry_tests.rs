//! The desktop entry text, its escaping, its paths and the `xdg-mime` calls
//! that register the URL scheme.

use std::path::Path;

use systemprompt_harness_shell::app::desktop_entry::{
    self, DesktopEntry, escape_string, quote_argument,
};

const ENTRY: DesktopEntry<'static> = DesktopEntry {
    name: "systemprompt Harness Canary",
    app_id: "io.systemprompt.harness.canary",
    scheme: "sp-harness-canary",
    executable: "/opt/harness/bin/harness",
};

fn line<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
}

#[test]
fn entry_names_the_app_its_scheme_and_its_window_class() {
    let text = ENTRY.render();
    assert!(text.contains("\n[Desktop Entry]\n"));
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
    assert!(
        !text
            .lines()
            .any(|line| !line.starts_with('#') && line.contains('@'))
    );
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
        Some("\"/srv/@SCHEME@/harness\" %u"),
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
        data.join("applications/io.systemprompt.harness.canary.desktop"),
    );
    assert_eq!(
        ENTRY.icon_path(data),
        data.join("icons/hicolor/256x256/apps/io.systemprompt.harness.canary.png"),
    );
    assert_eq!(
        desktop_entry::applications_dir(data),
        data.join("applications")
    );
}

#[test]
fn xdg_mime_is_asked_then_told_the_scheme_handler() {
    assert_eq!(desktop_entry::XDG_MIME, "xdg-mime");
    assert_eq!(
        ENTRY.query_arguments(),
        ["query", "default", "x-scheme-handler/sp-harness-canary"].map(str::to_owned),
    );
    assert_eq!(
        ENTRY.default_arguments(),
        [
            "default",
            "io.systemprompt.harness.canary.desktop",
            "x-scheme-handler/sp-harness-canary",
        ]
        .map(str::to_owned),
    );
}

#[test]
fn the_handler_query_matches_only_this_entry() {
    assert!(ENTRY.is_handler("io.systemprompt.harness.canary.desktop\n"));
    assert!(!ENTRY.is_handler("io.systemprompt.harness.desktop\n"));
    assert!(!ENTRY.is_handler(""));
}
