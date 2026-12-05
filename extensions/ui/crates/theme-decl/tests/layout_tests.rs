//! Layout constants and the stacking order, read through the css alias table.

use serde_json::json;
use systemprompt_theme_decl::{ResolveError, css_table, digest, resolve};

use super::fixture::{fixture, fixture_value, from_value};

fn with_layout() -> serde_json::Value {
    let mut value = fixture_value();
    value["layout"] = json!({
        "container-max": 1200,
        "header-height": 72,
        "sidebar-left-width": 280,
        "sidebar-right-width": 220,
        "card-border-width": 1,
    });
    value["z"] = json!({ "behind": -1, "header": 100, "modal": 1000, "toast": 9999 });
    value["css"]["--sp-container-max"] = json!({ "layout": "container-max" });
    value["css"]["--sp-header-height"] = json!({ "layout": "header-height" });
    value["css"]["--sp-sidebar-left-width"] = json!({ "layout": "sidebar-left-width" });
    value["css"]["--sp-sidebar-right-width"] = json!({ "layout": "sidebar-right-width" });
    value["css"]["--sp-card-border-width"] = json!({ "layout": "card-border-width" });
    value["css"]["--sp-z-behind"] = json!({ "z": "behind" });
    value["css"]["--sp-z-header"] = json!({ "z": "header" });
    value["css"]["--sp-z-modal"] = json!({ "z": "modal" });
    value["css"]["--sp-z-toast"] = json!({ "z": "toast" });
    value
}

fn rows(value: serde_json::Value) -> Vec<(String, String, String)> {
    let theme = resolve(&from_value(value).expect("parses")).expect("resolves");
    css_table(&theme)
        .expect("renders")
        .into_iter()
        .map(|row| (row.name.as_str().to_owned(), row.light, row.dark))
        .collect()
}

fn text(rows: &[(String, String, String)], css: &str) -> String {
    let (_, light, dark) = rows
        .iter()
        .find(|(name, _, _)| name == css)
        .expect("the row");
    assert_eq!(light, dark, "{css} does not vary by scheme");
    light.clone()
}

#[test]
fn layout_constants_are_written_in_px() {
    let rows = rows(with_layout());
    assert_eq!(text(&rows, "--sp-container-max"), "1200px");
    assert_eq!(text(&rows, "--sp-header-height"), "72px");
    assert_eq!(text(&rows, "--sp-sidebar-left-width"), "280px");
    assert_eq!(text(&rows, "--sp-sidebar-right-width"), "220px");
    assert_eq!(text(&rows, "--sp-card-border-width"), "1px");
}

#[test]
fn stacking_indexes_are_written_as_integers() {
    let rows = rows(with_layout());
    assert_eq!(text(&rows, "--sp-z-behind"), "-1");
    assert_eq!(text(&rows, "--sp-z-header"), "100");
    assert_eq!(text(&rows, "--sp-z-modal"), "1000");
    assert_eq!(text(&rows, "--sp-z-toast"), "9999");
}

#[test]
fn a_theme_without_layout_reads_unchanged() {
    let decl = fixture();
    assert!(decl.layout.is_empty());
    assert!(decl.z.is_empty());
    let mut value = fixture_value();
    value["layout"] = json!({});
    value["z"] = json!({});
    assert_eq!(digest(&from_value(value).expect("parses")), digest(&decl));
    assert_ne!(
        digest(&from_value(with_layout()).expect("parses")),
        digest(&decl)
    );
}

#[test]
fn an_alias_to_an_undeclared_constant_is_refused() {
    for target in [json!({ "layout": "gutter" }), json!({ "z": "popover" })] {
        let mut value = with_layout();
        value["css"]["--sp-missing"] = target;
        let error = resolve(&from_value(value).expect("parses")).expect_err("refused");
        assert!(matches!(error, ResolveError::UnknownName { .. }), "{error}");
    }
}

#[test]
fn a_negative_layout_length_is_refused() {
    let mut value = with_layout();
    value["layout"]["header-height"] = json!(-4);
    let error = resolve(&from_value(value).expect("parses")).expect_err("refused");
    assert!(matches!(error, ResolveError::OutOfRange { .. }), "{error}");
}

#[test]
fn a_fractional_stacking_index_does_not_parse() {
    let mut value = with_layout();
    value["z"]["modal"] = json!(1.5);
    assert!(from_value(value).is_err());
}
