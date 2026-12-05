use systemprompt_theme_decl::{
    Field, Origin, ResolveError, Role, SchemeName, SurfaceRole, TextRole, resolve,
};

use super::fixture::{fixture, fixture_value, from_value};

#[test]
fn the_fixture_resolves() {
    let theme = resolve(&fixture()).expect("resolves");
    assert_eq!(theme.id.as_str(), "fixture");
    let raised = theme.light.get(Role::Surface(SurfaceRole::Raised)).srgb;
    assert_eq!(raised.bytes(), [255, 255, 255]);
    let sunken = theme.light.surface.sunken;
    assert_eq!(sunken, theme.light.surface.panel);
    let app = theme.dark.surface.app.srgb;
    assert_eq!(app.bytes(), [21, 21, 21]);
}

#[test]
fn a_role_reference_takes_the_referenced_colour_and_may_replace_its_alpha() {
    let theme = resolve(&fixture()).expect("resolves");
    let primary = theme.light.text.primary;
    assert_eq!(theme.light.icon.primary, primary);
    let thumb = theme.light.scrollbar.thumb.srgb;
    assert_eq!(thumb.bytes(), primary.srgb.bytes());
    assert!((thumb.alpha - 0.28).abs() < 1e-12);
}

#[test]
fn a_reference_cycle_is_reported_with_its_path() {
    let mut value = fixture_value();
    value["schemes"]["dark"]["text"]["primary"] = serde_json::json!({ "role": "icon.primary" });
    let decl = from_value(value).expect("parses");
    let error = resolve(&decl).expect_err("a cycle");
    let ResolveError::Cycle { scheme, path } = &error else {
        panic!("not a cycle: {error}");
    };
    assert_eq!(*scheme, SchemeName::Dark);
    assert_eq!(path.first(), path.last());
    assert!(path.contains(&Role::Text(TextRole::Primary)));
    let message = error.to_string();
    assert!(
        message.contains("text.primary") && message.contains("icon.primary"),
        "{message}"
    );
}

#[test]
fn a_self_reference_is_a_cycle() {
    let mut value = fixture_value();
    value["schemes"]["light"]["surface"]["app"] = serde_json::json!({ "role": "surface.app" });
    let decl = from_value(value).expect("parses");
    assert!(matches!(resolve(&decl), Err(ResolveError::Cycle { .. })));
}

#[test]
fn an_unknown_role_is_refused_when_read() {
    let mut value = fixture_value();
    value["schemes"]["light"]["surface"]["app"] = serde_json::json!({ "role": "surface.nowhere" });
    assert!(from_value(value).is_err());
}

#[test]
fn a_missing_or_unknown_key_is_refused_when_read() {
    let mut missing = fixture_value();
    missing["schemes"]["light"]["text"]
        .as_object_mut()
        .expect("text")
        .remove("muted");
    assert!(from_value(missing).is_err());
    let mut extra = fixture_value();
    extra["schemes"]["light"]["text"]["loud"] = serde_json::json!({ "role": "text.primary" });
    assert!(from_value(extra).is_err());
}

#[test]
fn an_unknown_ramp_or_step_is_reported_where_it_is_named() {
    let mut value = fixture_value();
    value["schemes"]["light"]["surface"]["hover"] =
        serde_json::json!({ "ramp": "teal", "step": 100 });
    let error = resolve(&from_value(value).expect("parses")).expect_err("unknown ramp");
    assert!(
        matches!(
            &error,
            ResolveError::UnknownRamp {
                at: Origin::Role(SchemeName::Light, Role::Surface(SurfaceRole::Hover)),
                ..
            }
        ),
        "{error}"
    );
    let mut value = fixture_value();
    value["schemes"]["dark"]["surface"]["hover"] =
        serde_json::json!({ "ramp": "brand", "step": 450 });
    assert!(matches!(
        resolve(&from_value(value).expect("parses")),
        Err(ResolveError::UnknownStep { step: 450, .. })
    ));
    let mut value = fixture_value();
    value["css"]["--sp-primitive-brand-500"] =
        serde_json::json!({ "ramp": { "ramp": "teal", "step": 5 } });
    assert!(matches!(
        resolve(&from_value(value).expect("parses")),
        Err(ResolveError::UnknownRamp {
            at: Origin::Css(_),
            ..
        })
    ));
}

#[test]
fn out_of_range_numbers_and_translucent_mix_operands_are_refused() {
    let mut value = fixture_value();
    value["schemes"]["light"]["surface"]["app"] = serde_json::json!({ "oklch": [1.2, 0, 0] });
    assert!(matches!(
        resolve(&from_value(value).expect("parses")),
        Err(ResolveError::OutOfRange {
            field: Field::Lightness,
            ..
        })
    ));
    let mut value = fixture_value();
    value["schemes"]["light"]["surface"]["active"] = serde_json::json!({
        "mix": [{ "role": "text.primary", "alpha": 0.5 }, { "role": "surface.app" }],
        "ratio": 0.5
    });
    assert!(matches!(
        resolve(&from_value(value).expect("parses")),
        Err(ResolveError::TranslucentMix { .. })
    ));
    let mut value = fixture_value();
    value["motion"]["springs"]["press"]["bounce"] = serde_json::json!(1.5);
    assert!(matches!(
        resolve(&from_value(value).expect("parses")),
        Err(ResolveError::OutOfRange {
            field: Field::Bounce,
            ..
        })
    ));
}

#[test]
fn an_unsupported_schema_version_is_refused() {
    let mut value = fixture_value();
    value["schema"] = serde_json::json!(2);
    assert!(matches!(
        resolve(&from_value(value).expect("parses")),
        Err(ResolveError::UnsupportedSchema {
            found: 2,
            supported: 1
        })
    ));
}

#[test]
fn role_names_round_trip() {
    for role in Role::all() {
        let text = role.to_string();
        assert_eq!(text.parse::<Role>().expect("parses"), role, "{text}");
    }
    assert_eq!(Role::all().len(), 81);
}
