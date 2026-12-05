//! Extra colours, `transparent` mixes, gradients and channel triplets.

use serde_json::json;
use systemprompt_theme_decl::{ResolveError, SchemeName, TokenName, css_table, resolve};

use super::fixture::{fixture_value, from_value};

fn name(text: &str) -> TokenName {
    TokenName::try_from(text).expect("a token name")
}

fn with_extras(extras: serde_json::Value) -> serde_json::Value {
    let mut value = fixture_value();
    value["extras"] = json!({ "light": extras.clone(), "dark": extras });
    value
}

fn row(value: serde_json::Value, css: &str) -> (String, String) {
    let theme = resolve(&from_value(value).expect("parses")).expect("resolves");
    let rows = css_table(&theme).expect("renders");
    let found = rows
        .into_iter()
        .find(|row| row.name.as_str() == css)
        .expect("the row");
    (found.light, found.dark)
}

#[test]
fn an_extra_mixed_with_transparent_keeps_the_colour_and_scales_the_alpha() {
    let value = with_extras(json!({
        "shadow-color": { "role": "text.primary" },
        "shadow-a10": { "mix": [{ "extra": "shadow-color" }, "transparent"], "ratio": 0.1 },
        "wash": { "mix": ["transparent", { "role": "accent.base", "alpha": 0.5 }], "ratio": 0.6 },
    }));
    let theme = resolve(&from_value(value).expect("parses")).expect("resolves");
    for scheme in [SchemeName::Light, SchemeName::Dark] {
        let extras = theme.extras.get(scheme);
        let tint = extras[&name("shadow-a10")];
        let primary = theme.scheme(scheme).text.primary;
        assert_eq!(tint.oklch, primary.oklch);
        assert_eq!(tint.srgb.bytes(), primary.srgb.bytes());
        assert!((tint.srgb.alpha - 0.1).abs() < 1e-12);
        assert!((extras[&name("wash")].srgb.alpha - 0.2).abs() < 1e-12);
    }
}

#[test]
fn a_role_may_not_refer_to_an_extra() {
    let mut value = with_extras(json!({ "x": { "role": "text.primary" } }));
    value["schemes"]["light"]["text"]["muted"] = json!({ "extra": "x" });
    let error = resolve(&from_value(value).expect("parses")).expect_err("refused");
    assert!(matches!(error, ResolveError::ExtraInRole { .. }), "{error}");
}

#[test]
fn an_extra_cycle_is_reported_with_its_path() {
    let value = with_extras(json!({
        "a": { "extra": "b" },
        "b": { "mix": [{ "extra": "a" }, "transparent"], "ratio": 0.5 },
    }));
    let error = resolve(&from_value(value).expect("parses")).expect_err("a cycle");
    let ResolveError::ExtraCycle { path, .. } = &error else {
        panic!("not an extra cycle: {error}");
    };
    assert_eq!(path.first(), path.last());
}

#[test]
fn an_extra_set_in_one_scheme_only_is_refused() {
    let mut value = with_extras(json!({ "x": { "role": "text.primary" } }));
    value["extras"]["dark"] = json!({});
    let error = resolve(&from_value(value).expect("parses")).expect_err("refused");
    assert!(
        matches!(error, ResolveError::SchemeMismatch { group: "extra", .. }),
        "{error}"
    );
}

#[test]
fn a_css_name_for_a_missing_extra_is_refused() {
    let mut value = fixture_value();
    value["css"]["--sp-nowhere"] = json!({ "extra": "nowhere" });
    let error = resolve(&from_value(value).expect("parses")).expect_err("refused");
    assert!(
        matches!(error, ResolveError::UnknownName { kind: "extra", .. }),
        "{error}"
    );
}

#[test]
fn an_extra_renders_as_oklch_text() {
    let mut value = with_extras(json!({
        "chart-blue": { "oklch": [0.62, 0.19, 260] },
        "glass": { "mix": [{ "oklch": [1, 0, 0] }, "transparent"], "ratio": 0.78 },
    }));
    value["css"]["--sp-chart-blue"] = json!({ "extra": "chart-blue" });
    value["css"]["--sp-bg-glass"] = json!({ "extra": "glass" });
    assert_eq!(
        row(value.clone(), "--sp-chart-blue").0,
        "oklch(0.62 0.19 260)"
    );
    assert_eq!(row(value, "--sp-bg-glass").1, "oklch(1 0 0 / 0.78)");
}

#[test]
fn a_gradient_resolves_its_stops_in_each_scheme() {
    let mut value = with_extras(json!({ "sand": { "oklch": [0.93, 0.05, 75] } }));
    let gradient = json!({
        "angle": 135,
        "stops": [{ "color": { "extra": "sand" }, "at": 0 }, { "color": { "role": "surface.app" } }],
    });
    value["gradients"] =
        json!({ "light": { "brand": gradient.clone() }, "dark": { "brand": gradient } });
    value["css"]["--sp-brand-gradient"] = json!({ "gradient": "brand" });
    let theme = resolve(&from_value(value.clone()).expect("parses")).expect("resolves");
    let light = &theme.gradients.light[&name("brand")];
    assert_eq!(light.stops.len(), 2);
    assert_eq!(light.stops[1].0, theme.light.surface.app);
    let (light, dark) = row(value, "--sp-brand-gradient");
    assert!(
        light.starts_with("linear-gradient(135deg, oklch(0.93 0.05 75) 0%, oklch("),
        "{light}"
    );
    assert_ne!(light, dark);
}

#[test]
fn a_gradient_needs_two_stops_and_positions_in_range() {
    let mut value = fixture_value();
    let one = json!({ "angle": 90, "stops": [{ "color": { "role": "surface.app" } }] });
    value["gradients"] = json!({ "light": { "g": one.clone() }, "dark": { "g": one } });
    assert!(matches!(
        resolve(&from_value(value).expect("parses")),
        Err(ResolveError::OutOfRange { .. })
    ));
    let mut value = fixture_value();
    let far = json!({ "angle": 90, "stops": [
        { "color": { "role": "surface.app" }, "at": 0 },
        { "color": { "role": "surface.panel" }, "at": 140 },
    ] });
    value["gradients"] = json!({ "light": { "g": far.clone() }, "dark": { "g": far } });
    assert!(resolve(&from_value(value).expect("parses")).is_err());
}

#[test]
fn channels_write_rgb_hsl_and_hue() {
    let mut value = with_extras(json!({
        "white": { "oklch": [1, 0, 0] },
        "orange": { "oklch": [0.7567, 0.1574, 56.5] },
    }));
    value["css"]["--sp-color-white-rgb"] =
        json!({ "channels": { "of": { "extra": "white" }, "form": "rgb" } });
    value["css"]["--sp-white-hsl"] =
        json!({ "channels": { "of": { "extra": "white" }, "form": "hsl" } });
    value["css"]["--sp-brand-hue"] =
        json!({ "channels": { "of": { "extra": "orange" }, "form": "hue" } });
    value["css"]["--sp-color-primary-rgb"] =
        json!({ "channels": { "of": { "role": "text.primary" }, "form": "rgb" } });
    assert_eq!(
        row(value.clone(), "--sp-color-white-rgb").0,
        "255, 255, 255"
    );
    assert_eq!(row(value.clone(), "--sp-white-hsl").0, "0, 0%, 100%");
    let hue: f64 = row(value.clone(), "--sp-brand-hue")
        .0
        .parse()
        .expect("a number");
    assert!((20.0..40.0).contains(&hue), "{hue}");
    let theme = resolve(&from_value(value.clone()).expect("parses")).expect("resolves");
    let [r, g, b] = theme.dark.text.primary.srgb.bytes();
    assert_eq!(
        row(value, "--sp-color-primary-rgb").1,
        format!("{r}, {g}, {b}")
    );
}
