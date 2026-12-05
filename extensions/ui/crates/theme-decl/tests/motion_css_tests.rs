//! Spring duration and easing targets, plain durations, cubic-bezier
//! easings and composite transitions.

use serde_json::json;
use systemprompt_theme_decl::{ResolveError, SpringName, css_table, resolve};

use super::fixture::{fixture_value, from_value};

fn motion_value() -> serde_json::Value {
    let mut value = fixture_value();
    value["motion"]["durations"] = json!({ "micro": 80, "fast": 150, "normal": 250 });
    value["motion"]["easings"] = json!({
        "default": "ease",
        "out": "ease-out",
        "bounce": { "cubic_bezier": [0.34, 1.56, 0.64, 1] },
    });
    value["motion"]["transitions"] = json!({ "fast": { "duration": "fast", "easing": "default" } });
    for (css, target) in [
        ("--sp-duration-micro", json!({ "duration": "micro" })),
        ("--sp-animation-normal", json!({ "duration": "normal" })),
        ("--sp-ease-out", json!({ "easing": "out" })),
        ("--sp-ease-bounce", json!({ "easing": "bounce" })),
        ("--sp-transition-fast", json!({ "transition": "fast" })),
        ("--sp-duration-normal", json!({ "spring": "control" })),
        (
            "--sp-motion-control-easing",
            json!({ "spring_easing": "control" }),
        ),
    ] {
        value["css"][css] = target;
    }
    value
}

fn text(value: serde_json::Value, css: &str) -> String {
    let theme = resolve(&from_value(value).expect("parses")).expect("resolves");
    css_table(&theme)
        .expect("renders")
        .into_iter()
        .find(|row| row.name.as_str() == css)
        .map(|row| row.light)
        .expect("the row")
}

#[test]
fn plain_durations_easings_and_transitions_render() {
    let value = motion_value();
    assert_eq!(text(value.clone(), "--sp-duration-micro"), "80ms");
    assert_eq!(text(value.clone(), "--sp-animation-normal"), "250ms");
    assert_eq!(text(value.clone(), "--sp-ease-out"), "ease-out");
    assert_eq!(
        text(value.clone(), "--sp-ease-bounce"),
        "cubic-bezier(0.34, 1.56, 0.64, 1)"
    );
    assert_eq!(text(value, "--sp-transition-fast"), "150ms ease");
}

#[test]
fn a_spring_has_separate_duration_and_easing_targets() {
    let value = motion_value();
    let theme = resolve(&from_value(value.clone()).expect("parses")).expect("resolves");
    let control = theme.springs.get(SpringName::Control);
    assert_eq!(
        text(value.clone(), "--sp-duration-normal"),
        format!("{}ms", control.duration_ms)
    );
    let easing = text(value, "--sp-motion-control-easing");
    assert_eq!(easing, control.css());
    assert!(easing.starts_with("linear(0,"), "{easing}");
}

#[test]
fn a_transition_naming_a_missing_duration_is_refused() {
    let mut value = motion_value();
    value["motion"]["transitions"]["slow"] = json!({ "duration": "slow", "easing": "default" });
    let error = resolve(&from_value(value).expect("parses")).expect_err("refused");
    assert!(
        matches!(
            error,
            ResolveError::UnknownName {
                kind: "duration",
                ..
            }
        ),
        "{error}"
    );
}

#[test]
fn a_curve_with_an_x_outside_the_unit_range_is_refused() {
    let mut value = motion_value();
    value["motion"]["easings"]["bad"] = json!({ "cubic_bezier": [1.2, 0, 0.5, 1] });
    assert!(matches!(
        resolve(&from_value(value).expect("parses")),
        Err(ResolveError::OutOfRange { .. })
    ));
}

#[test]
fn an_unknown_easing_keyword_is_refused_when_read() {
    let mut value = motion_value();
    value["motion"]["easings"]["odd"] = json!("ease-sideways");
    assert!(from_value(value).is_err());
}
