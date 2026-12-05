use systemprompt_theme_decl::{
    Corners, Easing, Origin, ResolveError, SceneName, ShapeName, Stagger, Violation, resolve,
    validate,
};

use super::fixture::{fixture, fixture_value, from_value};

fn with_owed_tokens() -> serde_json::Value {
    let mut value = fixture_value();
    value["motion"]["scenes"] = serde_json::json!({
        "page_slide": { "duration": 0.35, "bounce": 0 },
        "dock_resolve": { "duration": 0.27, "bounce": 0.1 }
    });
    value["motion"]["stagger"] = serde_json::json!({ "step_ms": 30, "cap_ms": 200 });
    value["corners"] = serde_json::json!({ "notch": [18, 6, 18, 18], "round": [8, 8, 8, 8] });
    value["shapes"] = serde_json::json!({
        "card": "notch", "dialog": "notch", "control": "round", "brand_mark": "notch"
    });
    value
}

#[test]
fn a_theme_without_the_later_groups_resolves_to_none() {
    let theme = resolve(&fixture()).expect("resolves");
    assert!(theme.scenes.is_none());
    assert!(theme.stagger.is_none());
    assert!(theme.shapes.is_none());
}

#[test]
fn scene_springs_resolve_to_an_easing_and_a_duration() {
    let theme = resolve(&from_value(with_owed_tokens()).expect("parses")).expect("resolves");
    let scenes = theme.scenes.expect("scenes");
    for name in SceneName::ALL {
        let easing = scenes.get(*name);
        assert!(easing.duration_ms > 0, "{name}");
        assert!(easing.css().starts_with("linear(0"), "{name}");
    }
}

#[test]
fn a_bounced_scene_overshoots_and_an_unbounced_one_does_not() {
    let theme = resolve(&from_value(with_owed_tokens()).expect("parses")).expect("resolves");
    let scenes = theme.scenes.expect("scenes");
    let peak = |name| {
        scenes
            .get(name)
            .samples
            .iter()
            .copied()
            .fold(f64::MIN, f64::max)
    };
    assert!(peak(SceneName::DockResolve) > 1.0);
    assert!(peak(SceneName::PageSlide) <= 1.0 + 1e-9);
}

#[test]
fn the_stagger_steps_thirty_ms_and_stops_at_its_cap() {
    let theme = resolve(&from_value(with_owed_tokens()).expect("parses")).expect("resolves");
    let stagger = theme.stagger.expect("stagger");
    assert_eq!(
        stagger,
        Stagger {
            step_ms: 30.0,
            cap_ms: 200.0
        }
    );
    assert!((stagger.delay_ms(0)).abs() < f64::EPSILON);
    assert!((stagger.delay_ms(2) - 60.0).abs() < f64::EPSILON);
    assert!((stagger.delay_ms(50) - 200.0).abs() < f64::EPSILON);
}

#[test]
fn a_stagger_cap_below_its_step_is_refused() {
    let mut value = with_owed_tokens();
    value["motion"]["stagger"] = serde_json::json!({ "step_ms": 30, "cap_ms": 10 });
    let error = resolve(&from_value(value).expect("parses")).expect_err("refused");
    assert!(
        matches!(
            error,
            ResolveError::OutOfRange {
                at: Origin::Stagger,
                ..
            }
        ),
        "{error}"
    );
}

#[test]
fn shapes_resolve_to_their_corner_sets() {
    let theme = resolve(&from_value(with_owed_tokens()).expect("parses")).expect("resolves");
    let shapes = theme.shapes.expect("shapes");
    assert_eq!(
        *shapes.get(ShapeName::Card),
        Corners([18.0, 6.0, 18.0, 18.0])
    );
    assert_eq!(
        *shapes.get(ShapeName::Control),
        Corners([8.0, 8.0, 8.0, 8.0])
    );
}

#[test]
fn a_shape_naming_no_corner_set_is_refused() {
    let mut value = with_owed_tokens();
    value["shapes"]["dialog"] = serde_json::json!("missing");
    let error = resolve(&from_value(value).expect("parses")).expect_err("refused");
    assert!(
        matches!(
            error,
            ResolveError::UnknownName {
                at: Origin::Shape(ShapeName::Dialog),
                ..
            }
        ),
        "{error}"
    );
}

#[test]
fn an_overshooting_curve_must_declare_bounce() {
    let mut value = fixture_value();
    value["motion"]["easings"]["back"] =
        serde_json::json!({ "cubic_bezier": [0.34, 1.56, 0.64, 1] });
    let report = validate(&resolve(&from_value(value.clone()).expect("parses")).expect("resolves"));
    assert!(report.violations.iter().any(|v| matches!(
        v,
        Violation::UndeclaredBounce { easing } if easing.as_str() == "back"
    )));
    value["motion"]["easings"]["back"]["bounce"] = serde_json::json!(true);
    let report = validate(&resolve(&from_value(value).expect("parses")).expect("resolves"));
    assert!(
        !report
            .violations
            .iter()
            .any(|v| matches!(v, Violation::UndeclaredBounce { .. }))
    );
}

#[test]
fn curves_inside_the_unit_range_do_not_overshoot() {
    let curve: Easing =
        serde_json::from_value(serde_json::json!({ "cubic_bezier": [0.2, 0, 0, 1] }))
            .expect("parses");
    assert!(!curve.overshoots());
    let keyword: Easing = serde_json::from_value(serde_json::json!("ease-out")).expect("parses");
    assert!(!keyword.overshoots());
}
