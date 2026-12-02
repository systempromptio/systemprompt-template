//! Tests of the Android colour table: every row resolves, and each drawn
//! pair\n//! meets its contrast or is waived by the theme.\n
use std::path::Path;

use systemprompt_theme::{ResolvedTheme, SchemeName, ThemeDecl, contrast_ratio, resolve};

use super::*;
use crate::android_pairs::{drawn_pairs, role_of};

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
#[expect(
    clippy::match_same_arms,
    reason = "the arms name distinct cases that agree today"
)]
fn every_drawn_pair_meets_wcag_aa_or_its_waiver() {
    let theme = shipped();
    let mut failures = Vec::new();
    for dark in [false, true] {
        let pairs = drawn_pairs();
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

fn waiver(theme: &ResolvedTheme, fg: &str, bg: &str) -> systemprompt_theme::Waiver {
    let mut waiver = theme.waivers[0].clone();
    waiver.scheme = SchemeName::Light;
    waiver.fg = fg.parse().expect("a role");
    waiver.bg = bg.parse().expect("a role");
    waiver
}

#[test]
fn only_waivers_for_a_pair_the_phone_draws_are_written() {
    let mut theme = shipped();
    theme.waivers = vec![
        waiver(&theme, "text.on_accent", "accent.hover"),
        waiver(&theme, "text.primary", "surface.app"),
    ];
    let stamp = Stamp {
        theme: "systemprompt".to_owned(),
        digest: "digest".to_owned(),
    };
    let xml = waivers_xml(&theme, &stamp, false);
    assert!(!xml.contains("text.on_accent accent.hover"), "{xml}");
    assert!(xml.contains("text.primary surface.app"), "{xml}");
}
