//! The tokens the views read beyond the first schema: scene and stagger
//! aliases, the optional metrics and the danger fill.

use serde_json::{Value, json};
use systemprompt_theme_decl::{
    DANGER_FILL_TEXT, Origin, ResolveError, SchemeName, Violation, css_table, danger_fill_ratio,
    resolve, validate,
};

use super::fixture::{fixture, fixture_value, from_value};

fn with_motion(mut value: Value) -> Value {
    value["motion"]["scenes"] = json!({
        "page_slide": { "duration": 0.35, "bounce": 0 },
        "dock_resolve": { "duration": 0.27, "bounce": 0.1 }
    });
    value["motion"]["stagger"] = json!({ "step_ms": 30, "cap_ms": 200 });
    value
}

fn with_css(mut value: Value, name: &str, target: Value) -> Value {
    value["css"][name] = target;
    value
}

fn row(value: Value, name: &str) -> (String, String) {
    let theme = resolve(&from_value(value).expect("parses")).expect("resolves");
    let found = css_table(&theme)
        .expect("renders")
        .into_iter()
        .find(|row| row.name.as_str() == name)
        .expect("the row");
    (found.light, found.dark)
}

#[test]
fn scene_and_stagger_aliases_write_their_values() {
    let value = with_motion(fixture_value());
    let value = with_css(value, "--sp-stagger-step", json!({ "stagger": "step" }));
    let value = with_css(value, "--sp-stagger-cap", json!({ "stagger": "cap" }));
    let value = with_css(
        value,
        "--sp-page-slide",
        json!({ "scene_easing": "page_slide" }),
    );
    let value = with_css(
        value,
        "--sp-page-slide-ms",
        json!({ "scene": "page_slide" }),
    );
    assert_eq!(row(value.clone(), "--sp-stagger-step").0, "30ms");
    assert_eq!(row(value.clone(), "--sp-stagger-cap").1, "200ms");
    assert!(
        row(value.clone(), "--sp-page-slide")
            .0
            .starts_with("linear(")
    );
    assert!(row(value, "--sp-page-slide-ms").0.ends_with("ms"));
}

#[test]
fn an_alias_to_an_undeclared_group_is_refused() {
    let value = with_css(
        fixture_value(),
        "--sp-stagger-step",
        json!({ "stagger": "step" }),
    );
    let error = resolve(&from_value(value).expect("parses")).expect_err("no stagger");
    assert!(matches!(
        error,
        ResolveError::Undeclared {
            what: "stagger",
            ..
        }
    ));
    let value = with_css(fixture_value(), "--sp-danger-fill", json!("danger_fill"));
    let error = resolve(&from_value(value).expect("parses")).expect_err("no fill");
    assert!(matches!(
        error,
        ResolveError::Undeclared {
            what: "danger fill",
            ..
        }
    ));
}

#[test]
fn the_optional_metrics_read_and_are_range_checked() {
    let mut value = fixture_value();
    value["metrics"]["press_scale"] = json!(0.97);
    value["metrics"]["overlay_scale"] = json!(0.96);
    value["metrics"]["toast_timeout_ms"] = json!(6000);
    value["metrics"]["compact_below"] = json!(600);
    value["metrics"]["wide_from"] = json!(1200);
    let theme = resolve(&from_value(value.clone()).expect("parses")).expect("resolves");
    assert_eq!(theme.metrics.press_scale, Some(0.97));
    assert_eq!(theme.metrics.wide_from, Some(1200.0));
    assert_eq!(
        resolve(&fixture()).expect("resolves").metrics.press_scale,
        None
    );

    let mut big = value.clone();
    big["metrics"]["press_scale"] = json!(1.5);
    let error = resolve(&from_value(big).expect("parses")).expect_err("out of range");
    assert!(matches!(
        error,
        ResolveError::OutOfRange {
            at: Origin::Metric("press_scale"),
            ..
        }
    ));
    let mut crossed = value;
    crossed["metrics"]["wide_from"] = json!(500);
    let error = resolve(&from_value(crossed).expect("parses")).expect_err("crossed");
    assert!(matches!(
        error,
        ResolveError::OutOfRange {
            at: Origin::Metric("wide_from"),
            ..
        }
    ));
}

fn with_fill(lightness: f64) -> Value {
    let mut value = fixture_value();
    let fill = json!({ "oklch": [lightness, 0.2, 25] });
    value["danger_fill"] = json!({ "light": fill.clone(), "dark": fill });
    with_css(value, "--sp-danger-fill", json!("danger_fill"))
}

#[test]
fn a_deep_danger_fill_carries_white_text_at_aa() {
    let theme = resolve(&from_value(with_fill(0.5)).expect("parses")).expect("resolves");
    for scheme in [SchemeName::Light, SchemeName::Dark] {
        assert!(danger_fill_ratio(&theme, scheme).expect("declared") >= 4.5);
    }
    assert!(validate(&theme).is_clean());
    assert_eq!(DANGER_FILL_TEXT.bytes(), [255, 255, 255]);
    assert!(!row(with_fill(0.5), "--sp-danger-fill").0.is_empty());
}

#[test]
fn a_pale_danger_fill_fails_in_both_schemes() {
    let theme = resolve(&from_value(with_fill(0.85)).expect("parses")).expect("resolves");
    let failing: Vec<SchemeName> = validate(&theme)
        .violations
        .into_iter()
        .filter_map(|violation| match violation {
            Violation::DangerFill { scheme, .. } => Some(scheme),
            _ => None,
        })
        .collect();
    assert_eq!(failing, [SchemeName::Light, SchemeName::Dark]);
}

#[test]
fn a_theme_without_a_danger_fill_measures_none() {
    let theme = resolve(&fixture()).expect("resolves");
    assert!(theme.danger_fill.is_none());
    assert_eq!(danger_fill_ratio(&theme, SchemeName::Light), None);
}
