//! Contrast waivers: waived, stale, broken, unknown and repeated.

use serde_json::json;
use systemprompt_theme_decl::{Role, TextRole, Violation, resolve, validate};

use super::fixture::{fixture_value, from_value};

/// The fixture with light `text.muted` lowered so it fails some pairs.
fn failing() -> serde_json::Value {
    let mut value = fixture_value();
    value["schemes"]["light"]["text"]["muted"] = json!({ "oklch": [0.75, 0, 0] });
    value
}

fn report(value: serde_json::Value) -> systemprompt_theme_decl::Report {
    validate(&resolve(&from_value(value).expect("parses")).expect("resolves"))
}

fn waiver(fg: &str, bg: &str, floor: f64) -> serde_json::Value {
    json!({ "scheme": "light", "fg": fg, "bg": bg, "floor": floor,
            "reason": "the site's own value", "date": "2026-11-29" })
}

fn shortfalls() -> Vec<(String, String, f64)> {
    report(failing())
        .violations
        .iter()
        .map(|violation| match violation {
            Violation::Shortfall(s) => (s.pair.fg.to_string(), s.pair.bg.to_string(), s.ratio),
            other => panic!("not a shortfall: {other}"),
        })
        .collect()
}

#[test]
fn a_waiver_at_or_under_the_measured_ratio_waives_the_pair() {
    let failing_pairs = shortfalls();
    assert_ne!(failing_pairs, [] as [(String, String, f64); 0]);
    let mut value = failing();
    value["waivers"] = failing_pairs
        .iter()
        .map(|(fg, bg, ratio)| waiver(fg, bg, ratio - 0.01))
        .collect();
    let report = report(value);
    let listed: Vec<String> = report.violations.iter().map(ToString::to_string).collect();
    assert!(report.is_clean(), "{}", listed.join("\n"));
    assert_eq!(report.waived.len(), failing_pairs.len());
    for (waived, (fg, bg, ratio)) in report.waived.iter().zip(&failing_pairs) {
        assert_eq!(&waived.shortfall.pair.fg.to_string(), fg);
        assert_eq!(&waived.shortfall.pair.bg.to_string(), bg);
        assert!((waived.shortfall.ratio - ratio).abs() < f64::EPSILON);
        assert!(waived.floor < waived.shortfall.ratio);
    }
    assert!(
        failing_pairs
            .iter()
            .any(|(fg, _, _)| *fg == Role::Text(TextRole::Muted).to_string())
    );
}

#[test]
fn a_waiver_whose_pair_passes_is_stale() {
    let mut value = fixture_value();
    value["waivers"] = json!([waiver("text.primary", "surface.app", 1.0)]);
    let report = report(value);
    assert!(
        matches!(
            report.violations.as_slice(),
            [Violation::StaleWaiver { .. }]
        ),
        "{:?}",
        report.violations
    );
}

#[test]
fn a_waiver_whose_pair_fell_below_its_floor_is_broken() {
    let (fg, bg, ratio) = shortfalls().remove(0);
    let mut value = failing();
    value["waivers"] = json!([waiver(&fg, &bg, ratio + 0.05)]);
    let report = report(value);
    assert!(
        report
            .violations
            .iter()
            .any(|v| matches!(v, Violation::BrokenWaiver { .. })),
        "{:?}",
        report.violations
    );
    assert_eq!(report.waived, [] as [systemprompt_theme_decl::Waived; 0]);
}

#[test]
fn a_waiver_that_names_no_pair_in_the_table_is_reported() {
    let mut value = fixture_value();
    value["waivers"] = json!([waiver("text.primary", "text.secondary", 1.0)]);
    let report = report(value);
    assert!(matches!(
        report.violations.as_slice(),
        [Violation::UnknownWaiver { .. }]
    ));
    assert!(report.violations[0].to_string().contains("names no pair"));
}

#[test]
fn a_repeated_waiver_is_reported() {
    let (fg, bg, ratio) = shortfalls().remove(0);
    let mut value = failing();
    value["waivers"] = json!([
        waiver(&fg, &bg, ratio - 0.01),
        waiver(&fg, &bg, ratio - 0.01)
    ]);
    assert!(
        report(value)
            .violations
            .iter()
            .any(|v| matches!(v, Violation::DuplicateWaiver { .. }))
    );
}

#[test]
fn a_waiver_with_a_malformed_date_is_refused_when_read() {
    let mut value = fixture_value();
    let mut bad = waiver("text.primary", "surface.app", 1.0);
    bad["date"] = json!("29/11/2026");
    value["waivers"] = json!([bad]);
    assert!(from_value(value).is_err());
}
