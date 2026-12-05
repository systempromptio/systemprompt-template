//! Corners, elevation per scheme, named shadows, extra scale steps, fluid
//! type and tracking.

use serde_json::json;
use systemprompt_theme_decl::{ResolveError, SchemeName, TypeStep, css_table, resolve};

use super::fixture::{fixture, fixture_value, from_value};

fn rows(value: serde_json::Value) -> Vec<(String, String, String)> {
    let theme = resolve(&from_value(value).expect("parses")).expect("resolves");
    css_table(&theme)
        .expect("renders")
        .into_iter()
        .map(|row| (row.name.to_string(), row.light, row.dark))
        .collect()
}

fn light(value: &serde_json::Value, css: &str) -> String {
    rows(value.clone())
        .into_iter()
        .find(|row| row.0 == css)
        .map(|row| row.1)
        .expect("the row")
}

#[test]
fn a_notched_corner_set_sits_beside_the_uniform_radius() {
    let mut value = fixture_value();
    value["corners"] = json!({ "md": [8, 2, 8, 8], "main": [18, 18, 18, 18] });
    value["radius_extra"] = json!({ "xxl": [24, 24, 24, 24] });
    value["css"]["--sp-corners-md"] = json!({ "corners": "md" });
    value["css"]["--sp-card-radius-main"] = json!({ "corners": "main" });
    value["css"]["--sp-radius-xxl"] = json!({ "radius_extra": "xxl" });
    value["css"]["--sp-radius-md"] = json!({ "radius": "md" });
    assert_eq!(light(&value, "--sp-corners-md"), "8px 2px 8px 8px");
    assert_eq!(light(&value, "--sp-card-radius-main"), "18px");
    assert_eq!(light(&value, "--sp-radius-xxl"), "24px");
    let theme = resolve(&from_value(value).expect("parses")).expect("resolves");
    assert_eq!(theme.radius, fixture().radius);
}

#[test]
fn dark_elevation_defaults_to_the_shared_value_and_may_differ() {
    let theme = resolve(&fixture()).expect("resolves");
    assert_eq!(theme.elevation, theme.elevation_dark);
    let mut value = fixture_value();
    let mut dark = value["elevation"].clone();
    dark["md"] = json!([{ "x": 0, "y": 4, "blur": 8, "spread": 0, "color": { "oklch": [0, 0, 0], "alpha": 0.3 } }]);
    value["elevation_dark"] = dark;
    let shadow = rows(value)
        .into_iter()
        .find(|row| row.0 == "--sp-shadow-md")
        .expect("the row");
    assert_eq!(shadow.2, "0 4px 8px oklch(0 0 0 / 0.3)");
    assert_ne!(shadow.1, shadow.2);
}

#[test]
fn named_shadows_take_colour_expressions_in_each_scheme() {
    let mut value = fixture_value();
    let tint =
        |share: f64| json!({ "mix": [{ "role": "text.primary" }, "transparent"], "ratio": share });
    value["shadows"] = json!({
        "card": [
            { "x": 0, "y": 1, "blur": 2, "color": tint(0.04) },
            { "x": 0, "y": 0, "blur": 0, "spread": 1, "color": tint(0.07) },
        ],
        "focus-inset": [{ "x": 2, "y": 0, "blur": 0, "color": { "role": "accent.base" }, "inset": true }],
        "inner-glow": [],
    });
    value["css"]["--sp-shadow-card"] = json!({ "named_shadow": "card" });
    value["css"]["--sp-shadow-focus-inset"] = json!({ "named_shadow": "focus-inset" });
    value["css"]["--sp-shadow-inner-glow"] = json!({ "named_shadow": "inner-glow" });
    let table = rows(value.clone());
    let card = table
        .iter()
        .find(|row| row.0 == "--sp-shadow-card")
        .expect("card");
    assert!(card.1.starts_with("0 1px 2px oklch("), "{}", card.1);
    assert!(card.1.contains(" / 0.04), 0 0 0 1px oklch("), "{}", card.1);
    assert_ne!(card.1, card.2);
    assert!(light(&value, "--sp-shadow-focus-inset").starts_with("inset 2px 0 0 oklch("));
    assert_eq!(light(&value, "--sp-shadow-inner-glow"), "none");
}

#[test]
fn extra_space_steps_render_and_may_not_repeat_a_fixed_step() {
    let mut value = fixture_value();
    value["space_extra"] = json!({ "05": 2, "5": 20, "32": 128 });
    value["css"]["--sp-space-05"] = json!({ "space_extra": "05" });
    value["css"]["--sp-space-32"] = json!({ "space_extra": "32" });
    assert_eq!(light(&value, "--sp-space-05"), "2px");
    assert_eq!(light(&value, "--sp-space-32"), "128px");
    let theme = resolve(&from_value(value.clone()).expect("parses")).expect("resolves");
    assert_eq!(theme.space, fixture().space);
    value["space_extra"] = json!({ "md": 9 });
    let error = resolve(&from_value(value).expect("parses")).expect_err("refused");
    assert!(
        matches!(error, ResolveError::DuplicateStep { group: "space", .. }),
        "{error}"
    );
}

#[test]
fn a_fluid_size_is_its_maximum_for_a_toolkit_and_clamp_for_css() {
    let mut value = fixture_value();
    value["type"]["sizes"]["display"] = json!({ "min": 22, "rem": 1.1, "vw": 0.9, "max": 30 });
    value["type"]["extra_sizes"] =
        json!({ "2xs": 11, "kpi": { "min": 22, "rem": 1.1, "vw": 0.9, "max": 30 } });
    value["css"]["--sp-text-display"] = json!({ "size": "display" });
    value["css"]["--sp-text-2xs"] = json!({ "size_extra": "2xs" });
    value["css"]["--sp-text-kpi"] = json!({ "size_extra": "kpi" });
    let theme = resolve(&from_value(value.clone()).expect("parses")).expect("resolves");
    assert!((theme.ty.sizes.get(TypeStep::Display) - 30.0).abs() < f64::EPSILON);
    assert!((theme.ty.sizes.body - 13.0).abs() < f64::EPSILON);
    let clamp = "clamp(1.375rem, 1.1rem + 0.9vw, 1.875rem)";
    assert_eq!(light(&value, "--sp-text-display"), clamp);
    assert_eq!(light(&value, "--sp-text-kpi"), clamp);
    assert_eq!(light(&value, "--sp-text-2xs"), "11px");
    value["type"]["sizes"]["display"] = json!({ "min": 40, "rem": 1, "vw": 1, "max": 30 });
    assert!(resolve(&from_value(value).expect("parses")).is_err());
}

#[test]
fn tracking_is_written_in_em() {
    let mut value = fixture_value();
    value["type"]["tracking"] = json!({ "tight": -0.02, "normal": 0, "wide": 0.06 });
    for (css, step) in [
        ("--sp-tracking-tight", "tight"),
        ("--sp-tracking-normal", "normal"),
        ("--sp-tracking-wide", "wide"),
    ] {
        value["css"][css] = json!({ "tracking": step });
    }
    assert_eq!(light(&value, "--sp-tracking-tight"), "-0.02em");
    assert_eq!(light(&value, "--sp-tracking-normal"), "0");
    assert_eq!(light(&value, "--sp-tracking-wide"), "0.06em");
}

#[test]
fn values_without_a_scheme_read_the_same_in_both() {
    for (_, light, dark) in rows(fixture_value())
        .into_iter()
        .filter(|row| row.0.starts_with("--sp-space") || row.0.starts_with("--sp-font"))
    {
        assert_eq!(light, dark);
    }
    let theme = resolve(&fixture()).expect("resolves");
    assert_eq!(theme.elevation_for(SchemeName::Dark), &theme.elevation_dark);
}
