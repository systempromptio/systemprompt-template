use gpui_kit::WindowAppearance;
use systemprompt_harness_brand::Brand;
use systemprompt_harness_shared::theme::systemprompt_theme::{
    ResolvedColor, Scheme as Roles, validate,
};
use systemprompt_harness_shared::theme::{BrandTheme, Color, Palette, Scheme, highlight_theme};

use crate::TestResult;

fn palettes() -> Vec<(&'static str, &'static Palette)> {
    BrandTheme::all()
        .into_iter()
        .flat_map(|theme| [(theme.id, &theme.light), (theme.id, &theme.dark)])
        .collect()
}

fn same(token: Color, role: ResolvedColor) -> bool {
    let [r, g, b] = role.srgb.bytes();
    token.rgb() == u32::from_be_bytes([0, r, g, b])
        && (f64::from(token.alpha()) - role.srgb.alpha).abs() < 1e-6
}

fn assert_read_from(name: &str, p: &Palette, roles: &Roles<ResolvedColor>) {
    for (what, token, role) in [
        ("surface.app", p.surface.app, roles.surface.app),
        ("surface.overlay", p.surface.overlay, roles.surface.overlay),
        ("text.primary", p.text.primary, roles.text.primary),
        ("text.accent", p.text.accent, roles.text.accent),
        ("border.focus", p.border.focus, roles.border.focus),
        ("accent.base", p.accent.base, roles.accent.base),
        (
            "status.danger.solid",
            p.danger.solid,
            roles.status.danger.solid,
        ),
        ("diff.added_bg", p.diff.added_bg, roles.diff.added_bg),
        ("syntax.keyword", p.syntax.keyword, roles.syntax.keyword),
        (
            "selection.background",
            p.selection,
            roles.selection.background,
        ),
        ("scrollbar.thumb", p.scrollbar, roles.scrollbar.thumb),
        (
            "scrollbar.thumb_hover",
            p.scrollbar_hover,
            roles.scrollbar.thumb_hover,
        ),
    ] {
        assert!(
            same(token, role),
            "{name}: {what} is {}, the declaration resolves it to {}",
            token.to_hex(),
            role.srgb.hex()
        );
    }
}

#[test]
fn every_palette_is_read_from_its_resolved_declaration() {
    for theme in BrandTheme::all() {
        assert_read_from(theme.id, &theme.light, &theme.source.light);
        assert_read_from(theme.id, &theme.dark, &theme.source.dark);
    }
}

// Why: contrast is core's table, run on the declaration the palettes are read
// from; the shell keeps no copy of it.
#[test]
fn every_theme_passes_cores_contrast_table_in_both_schemes() {
    for theme in BrandTheme::all() {
        let report = validate(theme.source);
        assert!(
            report.is_clean(),
            "{}: {}",
            theme.id,
            report
                .violations
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        );
    }
}

#[test]
fn the_brand_accent_is_the_sites_orange() {
    let theme = BrandTheme::for_brand(Brand::Systemprompt);
    for roles in [&theme.source.light, &theme.source.dark] {
        let hue = roles.accent.base.oklch.hue();
        assert!(
            (35.0..=75.0).contains(&hue),
            "accent hue {hue} is not orange"
        );
    }
}

#[test]
fn palettes_declare_their_appearance() {
    for theme in BrandTheme::all() {
        assert!(!theme.light.dark);
        assert!(theme.dark.dark);
        assert!(
            theme.source.light.surface.app.srgb.relative_luminance()
                > theme.source.dark.surface.app.srgb.relative_luminance()
        );
    }
}

#[test]
fn brands_map_to_their_themes() {
    assert_eq!(
        BrandTheme::for_brand(Brand::Systemprompt).id,
        "systemprompt"
    );
}

#[test]
fn the_brand_palette_and_graphite_are_both_listed() {
    let ids: Vec<&str> = BrandTheme::all()
        .into_iter()
        .map(|theme| theme.id)
        .collect();
    assert_eq!(ids, ["systemprompt", "graphite"]);
    for id in ids {
        assert_eq!(palettes().iter().filter(|(name, _)| *name == id).count(), 2);
    }
}

#[test]
fn scheme_keys_round_trip_and_resolve() {
    for scheme in Scheme::ALL {
        assert_eq!(Scheme::from_key(scheme.key()), Some(scheme));
    }
    assert_eq!(Scheme::from_key("sepia"), None);
    assert!(Scheme::System.is_dark(WindowAppearance::Dark));
    assert!(!Scheme::System.is_dark(WindowAppearance::Light));
    assert!(Scheme::Dark.is_dark(WindowAppearance::Light));
    assert!(!Scheme::Light.is_dark(WindowAppearance::Dark));
}

#[test]
fn syntax_palette_deserialises_into_the_toolkit_theme() -> TestResult {
    for theme in BrandTheme::all() {
        for palette in [&theme.light, &theme.dark] {
            let highlight = highlight_theme(theme.id, palette)
                .ok_or_else(|| format!("{} did not produce a highlight theme", theme.id))?;
            let keyword = highlight.style("keyword").and_then(|style| style.color);
            assert_eq!(keyword, Some(palette.syntax.keyword.hsla()));
        }
    }
    Ok(())
}
