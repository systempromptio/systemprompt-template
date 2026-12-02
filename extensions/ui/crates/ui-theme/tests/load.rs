//! A theme file on disk loads through the same function as the embedded ones.
#![expect(clippy::expect_used, reason = "a test helper fails by panicking")]

mod common;

use systemprompt_ui_theme::source::{
    IsoDate, ThemeDecl, Violation, Waiver, digest, resolve, validate,
};
use systemprompt_ui_theme::{Embedded, ThemeError, UiTheme};

fn scratch(name: &str, body: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("ui-theme-load-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create a scratch directory");
    let path = dir.join(name);
    std::fs::write(&path, body).expect("write the theme file");
    path
}

#[test]
fn a_file_loads_to_the_same_tokens_as_the_embedded_theme() {
    for brand in Embedded::ALL {
        let path = scratch(&format!("{}.json", brand.id()), brand.declaration());
        let loaded = UiTheme::load(&path).expect("the file loads");
        let embedded = UiTheme::embedded(brand);
        assert_eq!(loaded.digest(), embedded.digest());
        assert_eq!(loaded.families(), embedded.families());
        for dark in [false, true] {
            assert_eq!(
                common::render(loaded.tokens(dark)),
                common::render(embedded.tokens(dark))
            );
        }
    }
}

#[test]
fn the_digest_is_cores_digest_of_the_declaration() {
    for brand in Embedded::ALL {
        let decl: ThemeDecl = serde_json::from_str(brand.declaration()).expect("parses");
        assert_eq!(UiTheme::embedded(brand).digest(), digest(&decl));
    }
}

// Light muted text painted in the page colour: every pair it is measured
// in falls short.
fn faded() -> ThemeDecl {
    let mut decl: ThemeDecl =
        serde_json::from_str(Embedded::Systemprompt.declaration()).expect("parses");
    decl.schemes.light.text.muted = decl.schemes.light.surface.app.clone();
    decl
}

#[test]
fn a_contrast_violation_refuses_the_load() {
    let source = serde_json::to_string(&faded()).expect("serialises");
    assert!(matches!(
        UiTheme::from_json(&source, None),
        Err(ThemeError::Contrast(violations)) if !violations.is_empty()
    ));
}

#[test]
fn a_waived_pair_is_not_a_violation() {
    let mut decl = faded();
    let report = validate(&resolve(&decl).expect("resolves"));
    let date: IsoDate = serde_json::from_str("\"2026-11-29\"").expect("a date");
    for violation in report.violations {
        let Violation::Shortfall(shortfall) = violation else {
            panic!("only shortfalls are expected: {violation}");
        };
        decl.waivers.push(Waiver {
            scheme: shortfall.scheme,
            fg: shortfall.pair.fg,
            bg: shortfall.pair.bg,
            floor: shortfall.ratio,
            reason: "test".to_owned(),
            date: date.clone(),
        });
    }
    assert_ne!(decl.waivers.len(), 0);
    let source = serde_json::to_string(&decl).expect("serialises");
    UiTheme::from_json(&source, None).expect("a theme whose shortfalls are waived loads");
}

#[test]
fn a_broken_file_is_an_error_not_a_panic() {
    let missing = std::env::temp_dir().join("ui-theme-load-missing/none.json");
    assert!(matches!(
        UiTheme::load(&missing),
        Err(ThemeError::Read { .. })
    ));
    let path = scratch("broken.json", "{\"schema\": 1}");
    assert!(matches!(UiTheme::load(&path), Err(ThemeError::Parse(_))));
}
