//! The css alias table and the digest over the added groups.

use serde_json::json;
use systemprompt_theme_decl::{css_table, digest, resolve};

use super::fixture::{fixture, fixture_value, from_value};

#[test]
fn the_table_lists_every_alias_in_name_order() {
    let decl = fixture();
    let rows = css_table(&resolve(&decl).expect("resolves")).expect("renders");
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
    assert_eq!(rows.len(), decl.css.len());
}

#[test]
fn fixture_rows_are_formatted_text() {
    let rows = css_table(&resolve(&fixture()).expect("resolves")).expect("renders");
    let find = |name: &str| {
        rows.iter()
            .find(|row| row.name.as_str() == name)
            .expect(name)
    };
    let accent = find("--sp-accent");
    assert!(accent.light.starts_with("oklch(") && accent.dark.starts_with("oklch("));
    assert_eq!(find("--sp-space-2").light, "8px");
    assert_eq!(find("--sp-text-sm").light, "13px");
    assert_eq!(find("--sp-font-semibold").light, "600");
    let primary = find("--sp-text-primary");
    assert_ne!(primary.light, primary.dark);
    let body = find("--sp-font-body");
    assert_eq!(body.light, body.dark);
}

#[test]
fn empty_added_groups_keep_the_digest() {
    let original = digest(&fixture());
    let mut value = fixture_value();
    value["extras"] = json!({ "light": {}, "dark": {} });
    value["shadows"] = json!({});
    value["waivers"] = json!([]);
    value["motion"]["durations"] = json!({});
    assert_eq!(digest(&from_value(value).expect("parses")), original);
}

#[test]
fn the_digest_covers_the_added_groups() {
    let original = digest(&fixture());
    let mut value = fixture_value();
    value["space_extra"] = json!({ "05": 2 });
    assert_ne!(digest(&from_value(value).expect("parses")), original);
    let mut value = fixture_value();
    value["waivers"] = json!([{ "scheme": "dark", "fg": "text.muted", "bg": "surface.app",
        "floor": 4.0, "reason": "r", "date": "2026-11-29" }]);
    assert_ne!(digest(&from_value(value).expect("parses")), original);
}
