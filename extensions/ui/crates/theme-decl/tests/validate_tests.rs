use systemprompt_theme_decl::{
    AccentRole, ContrastPair, PairKind, Report, Role, SchemeName, Shortfall, SurfaceRole, TextRole,
    Violation, contrast_pairs, measure, resolve, validate,
};

use super::fixture::{fixture, fixture_value, from_value};

fn shortfalls(report: Report) -> Vec<Shortfall> {
    report
        .violations
        .into_iter()
        .filter_map(|violation| match violation {
            Violation::Shortfall(shortfall) => Some(shortfall),
            _ => None,
        })
        .collect()
}

#[test]
fn the_fixture_validates_clean_in_both_schemes() {
    let report = validate(&resolve(&fixture()).expect("resolves"));
    let listed: Vec<String> = report.violations.iter().map(ToString::to_string).collect();
    assert!(report.is_clean(), "{}", listed.join("\n"));
    assert_eq!(report.waived, [] as [systemprompt_theme_decl::Waived; 0]);
}

#[test]
fn lowering_text_contrast_names_the_failing_pair() {
    let mut value = fixture_value();
    value["schemes"]["light"]["text"]["muted"] = serde_json::json!({ "oklch": [0.75, 0, 0] });
    let violations = shortfalls(validate(
        &resolve(&from_value(value).expect("parses")).expect("resolves"),
    ));
    let muted: Vec<_> = violations
        .iter()
        .filter(|v| v.pair.fg == Role::Text(TextRole::Muted))
        .collect();
    assert_ne!(muted, [] as [&systemprompt_theme_decl::Shortfall; 0]);
    for violation in &muted {
        assert_eq!(violation.scheme, SchemeName::Light);
        assert!((violation.threshold - 4.5).abs() < f64::EPSILON);
        assert!(violation.ratio < violation.threshold);
    }
    let message = muted[0].to_string();
    assert!(message.starts_with("light: text.muted on "), "{message}");
    assert!(message.contains("needs 4.5"), "{message}");
}

#[test]
fn the_pair_table_covers_every_threshold_class() {
    let pairs = contrast_pairs();
    for kind in [
        PairKind::Text,
        PairKind::LargeText,
        PairKind::Icon,
        PairKind::Border,
        PairKind::Focus,
    ] {
        assert!(pairs.iter().any(|pair| pair.kind == kind), "{kind:?}");
    }
    assert!((PairKind::LargeText.threshold() - 3.0).abs() < f64::EPSILON);
    assert!((PairKind::Text.threshold() - 4.5).abs() < f64::EPSILON);
}

#[test]
fn large_text_pairs_cover_headings() {
    let large: Vec<_> = contrast_pairs()
        .into_iter()
        .filter(|pair| pair.kind == PairKind::LargeText)
        .collect();
    for level in [TextRole::Primary, TextRole::Accent] {
        let pair = (Role::Text(level), Role::Surface(SurfaceRole::Active));
        assert!(large.iter().any(|p| (p.fg, p.bg) == pair), "{level:?}");
    }
    assert!(
        large
            .iter()
            .all(|p| (p.kind.threshold() - 3.0).abs() < f64::EPSILON)
    );
}

#[test]
fn the_accent_base_decorates_every_frame_ground_at_three_to_one() {
    let pairs = contrast_pairs();
    for ground in [
        SurfaceRole::App,
        SurfaceRole::Panel,
        SurfaceRole::Raised,
        SurfaceRole::Sunken,
    ] {
        let row = pairs
            .iter()
            .find(|p| p.fg == Role::Accent(AccentRole::Base) && p.bg == Role::Surface(ground))
            .unwrap_or_else(|| panic!("accent.base on {ground:?}"));
        assert_eq!(row.kind, PairKind::Border);
        assert!((row.kind.threshold() - 3.0).abs() < f64::EPSILON);
    }
}

#[test]
fn on_accent_text_is_measured_only_on_the_fill_and_its_states() {
    let grounds: Vec<_> = contrast_pairs()
        .into_iter()
        .filter(|p| p.fg == Role::Text(TextRole::OnAccent))
        .map(|p| (p.bg, p.kind))
        .collect();
    assert_eq!(
        grounds,
        [AccentRole::Fill, AccentRole::Hover, AccentRole::Active]
            .map(|fill| (Role::Accent(fill), PairKind::Text))
    );
}

#[test]
fn the_fixture_accent_base_passes_on_the_page_in_both_schemes() {
    let theme = resolve(&fixture()).expect("resolves");
    for scheme in [SchemeName::Light, SchemeName::Dark] {
        let pair = ContrastPair {
            fg: Role::Accent(AccentRole::Base),
            bg: Role::Surface(SurfaceRole::App),
            kind: PairKind::Border,
        };
        let ratio = measure(theme.scheme(scheme), pair);
        assert!(ratio >= 3.0, "{scheme}: {ratio}");
        assert!(
            !shortfalls(validate(&theme))
                .iter()
                .any(|v| v.scheme == scheme && v.pair == pair)
        );
    }
}

#[test]
fn a_heading_below_three_to_one_names_the_large_text_pair() {
    let mut value = fixture_value();
    value["schemes"]["dark"]["text"]["primary"] = serde_json::json!({ "oklch": [0.3, 0, 0] });
    let violations = shortfalls(validate(
        &resolve(&from_value(value).expect("parses")).expect("resolves"),
    ));
    let large: Vec<_> = violations
        .iter()
        .filter(|v| {
            v.pair.kind == PairKind::LargeText && v.pair.fg == Role::Text(TextRole::Primary)
        })
        .collect();
    assert_ne!(large, [] as [&systemprompt_theme_decl::Shortfall; 0]);
    for violation in &large {
        assert_eq!(violation.scheme, SchemeName::Dark);
        assert!((violation.threshold - 3.0).abs() < f64::EPSILON);
        assert!(violation.ratio < violation.threshold);
        let message = violation.to_string();
        assert!(
            message.starts_with("dark: text.primary on surface.active"),
            "{message}"
        );
        assert!(message.contains("needs 3 (LargeText)"), "{message}");
    }
}
