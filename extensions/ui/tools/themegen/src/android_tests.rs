//! Tests of the Android colour table: every row resolves, and each drawn
//! pair\n//! meets its contrast or is waived by the theme.\n
use std::path::Path;

use systemprompt_theme::{ResolvedTheme, SchemeName, ThemeDecl, contrast_ratio, resolve};

use super::*;

fn shipped() -> ResolvedTheme {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes/systemprompt/theme.json");
    let text = std::fs::read_to_string(&path).expect("the shipped theme reads");
    let decl: ThemeDecl = serde_json::from_str(&text).expect("the shipped theme parses");
    resolve(&decl).expect("the shipped theme resolves")
}

fn colour(theme: &ResolvedTheme, dark: bool, name: &str) -> Rgba {
    let (_, source) = ANDROID
        .iter()
        .find(|(row, _)| *row == name)
        .unwrap_or_else(|| panic!("no row {name}"));
    source.resolve(theme, dark).expect("every row resolves")
}

// Why: the pairs the design module's ContrastPair.kt draws, as (fg, bg,
// minimum).
const TEXT: f64 = 4.5;
const EDGE: f64 = 3.0;
const PAIRS: &[(&str, &str, f64)] = &[
    ("on_primary", "primary", TEXT),
    ("on_primary_container", "primary_container", TEXT),
    ("on_secondary", "secondary", TEXT),
    ("on_secondary_container", "secondary_container", TEXT),
    ("on_tertiary_container", "tertiary_container", TEXT),
    ("on_error", "error", TEXT),
    ("on_error_container", "error_container", TEXT),
    ("on_surface", "surface", TEXT),
    ("on_surface", "surface_container_lowest", TEXT),
    ("on_surface", "surface_container_low", TEXT),
    ("on_surface", "surface_container_highest", TEXT),
    ("on_surface", "surface_container_high", TEXT),
    ("on_surface_variant", "surface", TEXT),
    ("on_surface_variant", "surface_container_lowest", TEXT),
    ("on_surface_variant", "surface_container_low", TEXT),
    ("accent_text", "surface", TEXT),
    ("accent_text", "surface_container_lowest", TEXT),
    ("secondary", "surface", TEXT),
    ("error", "surface", TEXT),
    ("error", "surface_container_lowest", TEXT),
    ("inverse_on_surface", "inverse_surface", TEXT),
    ("on_brand", "brand", TEXT),
    ("outline", "surface", EDGE),
    ("outline", "surface_container_lowest", EDGE),
    ("primary", "surface_container_lowest", EDGE),
];

fn role_of(name: &str) -> Option<&'static str> {
    ANDROID
        .iter()
        .find(|(row, _)| *row == name)
        .and_then(|(_, source)| match source {
            Source::Role(role) => Some(*role),
            _ => None,
        })
}

// Why: a pair the theme waives may sit under AA, but only at or above the
// waiver's floor and only while it still fails; the waiver list is the theme's.
fn waiver_floor(theme: &ResolvedTheme, dark: bool, fg: &str, bg: &str) -> Option<f64> {
    let (fg, bg) = (role_of(fg)?, role_of(bg)?);
    theme
        .waivers
        .iter()
        .find(|w| {
            matches!(w.scheme, SchemeName::Dark) == dark
                && w.fg.to_string() == fg
                && w.bg.to_string() == bg
        })
        .map(|w| w.floor)
}

const STATUSES: &[&str] = &["running", "waiting", "succeeded", "failed", "denied"];

#[test]
fn every_row_resolves_opaque_in_both_schemes() {
    let theme = shipped();
    for dark in [false, true] {
        for (name, source) in ANDROID {
            let colour = source.resolve(&theme, dark).expect("every row resolves");
            assert!(colour.is_opaque(), "{name} (dark {dark}) is translucent");
        }
    }
}

#[test]
fn every_drawn_pair_meets_wcag_aa_or_its_waiver() {
    let theme = shipped();
    let mut failures = Vec::new();
    for dark in [false, true] {
        let mut pairs: Vec<(String, String, f64)> = PAIRS
            .iter()
            .map(|(fg, bg, min)| ((*fg).to_owned(), (*bg).to_owned(), *min))
            .collect();
        for status in STATUSES {
            let fg = format!("status_{status}_fg");
            let container = format!("status_{status}_container");
            pairs.push((fg.clone(), "surface".to_owned(), TEXT));
            pairs.push((fg.clone(), "surface_container_lowest".to_owned(), TEXT));
            pairs.push((
                format!("status_{status}_on_container"),
                container.clone(),
                TEXT,
            ));
            pairs.push((fg, container, EDGE));
        }
        for (fg, bg, min) in pairs {
            let ratio = contrast_ratio(colour(&theme, dark, &fg), colour(&theme, dark, &bg));
            match waiver_floor(&theme, dark, &fg, &bg) {
                Some(_) if ratio >= min => failures.push(format!(
                    "dark {dark}: {fg} on {bg} is {ratio:.2} and passes; its waiver is stale"
                )),
                Some(floor) if ratio < floor => failures.push(format!(
                    "dark {dark}: {fg} on {bg} is {ratio:.2}, under its waiver floor {floor}"
                )),
                Some(_) => {},
                None if ratio < min => failures.push(format!(
                    "dark {dark}: {fg} on {bg} is {ratio:.2}, needs {min} and the theme waives nothing"
                )),
                None => {},
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn an_unknown_extra_is_refused() {
    let theme = shipped();
    assert!(matches!(
        Source::Extra("no-such-extra").resolve(&theme, false),
        Err(Error::Extra("no-such-extra"))
    ));
}

#[test]
fn android_hex_is_upper_case_with_alpha_first() {
    let opaque = Rgba::opaque([240, 14, 171]);
    let solid = android_hex(opaque);
    assert_eq!(solid.len(), 7);
    assert!(solid.starts_with('#'));
    assert_eq!(solid, solid.to_uppercase());
    let half = android_hex(Rgba {
        alpha: 0.5,
        ..opaque
    });
    assert_eq!(half.len(), 9);
    assert!(half.starts_with("#80"), "{half}");
    assert!(half.ends_with(&solid[1..]), "{half}");
}
