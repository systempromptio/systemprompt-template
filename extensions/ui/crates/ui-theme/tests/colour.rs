//! Colour themes: every embedded one resolves over every brand in both
//! schemes and clears contrast; switching changes the colours `current`
//! hands out, and switching back restores the brand's exactly; the brand's
//! identity (fonts, radii, type) stays the brand's.

mod common;

use std::sync::Mutex;

use systemprompt_ui_theme::source::{
    AA_LARGE, AA_TEXT, AccentRole, ContrastPair, PairKind, Rgba, Role, SchemeName, SurfaceRole,
    TextRole, contrast_ratio, measure, validate,
};
use systemprompt_ui_theme::{
    BRAND_COLOURS, Embedded, ThemeError, UiTheme, colour_theme, colour_themes, current,
    set_colour_theme, swatch,
};

// Why: the chosen colour theme is process state; the tests that switch it
// take turns.
static SWITCH: Mutex<()> = Mutex::new(());

fn embedded_ids() -> Vec<&'static str> {
    colour_themes()
        .iter()
        .map(|theme| theme.id)
        .filter(|id| *id != BRAND_COLOURS)
        .collect()
}

#[test]
fn the_brand_comes_first_and_the_set_is_embedded() {
    let all = colour_themes();
    assert_eq!(all.first().map(|t| t.id), Some(BRAND_COLOURS));
    assert!(
        embedded_ids().len() >= 31,
        "{} colour themes",
        embedded_ids().len()
    );
    let mut ids = embedded_ids();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), embedded_ids().len(), "an id repeats");
}

#[test]
fn every_colour_theme_resolves_in_both_schemes_over_every_brand() {
    for brand in Embedded::ALL {
        for id in embedded_ids() {
            let theme = UiTheme::embedded(brand)
                .coloured(id)
                .unwrap_or_else(|e| panic!("{id} over {}: {e}", brand.id()));
            for dark in [false, true] {
                assert_eq!(theme.tokens(dark).kit.dark, dark);
            }
        }
    }
}

const fn pair(fg: Role, bg: Role, kind: PairKind) -> ContrastPair {
    ContrastPair { fg, bg, kind }
}

#[test]
fn every_colour_theme_clears_contrast() {
    let app = Role::Surface(SurfaceRole::App);
    let checks = [
        (
            pair(Role::Text(TextRole::Primary), app, PairKind::Text),
            AA_TEXT,
        ),
        (
            pair(Role::Text(TextRole::Muted), app, PairKind::Text),
            AA_LARGE,
        ),
        (
            pair(
                Role::Text(TextRole::OnAccent),
                Role::Accent(AccentRole::Fill),
                PairKind::Text,
            ),
            AA_TEXT,
        ),
    ];
    for id in embedded_ids() {
        let theme = UiTheme::embedded(Embedded::Systemprompt)
            .coloured(id)
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        let resolved = theme.resolved();
        assert!(validate(resolved).is_clean(), "{id} has violations");
        for scheme in [SchemeName::Light, SchemeName::Dark] {
            for (check, floor) in &checks {
                let ratio = measure(resolved.scheme(scheme), *check);
                assert!(
                    ratio >= *floor,
                    "{id} {scheme}: {} on {} is {ratio:.2}",
                    check.fg,
                    check.bg
                );
            }
        }
    }
}

// Why: over a live native material the chrome and the conversation draw the
// theme's material tint (`materials.surface`: the kit's base colour, the
// panel, at the declared alpha) and the system's material shows through it.
// The material is not the theme's to name, so the tint is composed over each
// surface the theme declares for a window, which bounds what a reader sees;
// a tool row's quiet fill (the hover or active layer) lies on top of that.
fn composed(theme: &'static UiTheme, scheme: SchemeName) -> Vec<(String, Rgba)> {
    let tint = f64::from(theme.tokens(scheme == SchemeName::Dark).material.surface.a);
    let resolved = theme.resolved().scheme(scheme);
    let surface = |role| resolved.get(Role::Surface(role)).srgb;
    let tint = Rgba {
        alpha: tint,
        ..surface(SurfaceRole::Panel)
    };
    let mut grounds = Vec::new();
    for backdrop in [SurfaceRole::App, SurfaceRole::Panel, SurfaceRole::Raised] {
        let material = tint.over(surface(backdrop));
        grounds.push((format!("the material over {backdrop:?}"), material));
        for row in [SurfaceRole::Hover, SurfaceRole::Active] {
            grounds.push((
                format!("a {row:?} tool row on the material over {backdrop:?}"),
                surface(row).over(material),
            ));
        }
    }
    grounds
}

#[test]
fn text_clears_contrast_on_the_composed_material() {
    let floors = [
        (TextRole::Primary, AA_TEXT),
        (TextRole::Secondary, AA_TEXT),
        (TextRole::Muted, AA_LARGE),
    ];
    let mut failed = Vec::new();
    for brand in Embedded::ALL {
        // Why: DynWork ships its spec's colours as declared and records the
        // pairs under the floor as waivers in its own theme.json.
        if brand == Embedded::Dynwork {
            continue;
        }
        let theme = UiTheme::embedded(brand);
        for scheme in [SchemeName::Light, SchemeName::Dark] {
            let resolved = theme.resolved().scheme(scheme);
            for (ground, backdrop) in composed(theme, scheme) {
                for (role, floor) in floors {
                    let ratio = contrast_ratio(resolved.get(Role::Text(role)).srgb, backdrop);
                    if ratio < floor {
                        failed.push(format!(
                            "{} {scheme}: {role:?} on {ground} is {ratio:.2}, below {floor}",
                            brand.id()
                        ));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn a_colour_theme_keeps_the_brands_identity() {
    for brand in Embedded::ALL {
        let own = UiTheme::embedded(brand);
        let theme = own.coloured("nord").expect("nord builds");
        assert_eq!(theme.id(), own.id());
        assert_eq!(theme.families(), own.families());
        assert_eq!(theme.brand_family(), own.brand_family());
        assert_eq!(theme.fonts().len(), own.fonts().len());
        let (a, b) = (theme.tokens(false), own.tokens(false));
        assert_eq!(format!("{:?}", a.kit.radius), format!("{:?}", b.kit.radius));
        assert_eq!(format!("{:?}", a.kit.ty), format!("{:?}", b.kit.ty));
        assert_eq!(format!("{:?}", a.layout), format!("{:?}", b.layout));
        assert_eq!(format!("{:?}", a.motion), format!("{:?}", b.motion));
    }
}

#[test]
fn switching_changes_the_colours_and_switching_back_restores_them() {
    let _turn = SWITCH
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let brand = current();
    let before = common::render(brand.tokens(false));
    let ground = brand.tokens(false).kit.c.bg_base;

    set_colour_theme(Some("dracula")).expect("dracula is embedded");
    assert_eq!(colour_theme(), Some("dracula"));
    assert_ne!(
        format!("{:?}", current().tokens(false).kit.c.bg_base),
        format!("{ground:?}")
    );

    set_colour_theme(Some("nord")).expect("nord is embedded");
    assert_eq!(colour_theme(), Some("nord"));

    set_colour_theme(None).expect("the brand's colours");
    assert_eq!(colour_theme(), None);
    assert!(std::ptr::eq(current(), brand));
    assert_eq!(common::render(current().tokens(false)), before);

    set_colour_theme(Some("dracula")).expect("dracula again");
    set_colour_theme(Some(BRAND_COLOURS)).expect("the brand's colours by id");
    assert_eq!(colour_theme(), None);
    assert_eq!(common::render(current().tokens(false)), before);
}

#[test]
fn an_unknown_id_is_refused_and_changes_nothing() {
    let _turn = SWITCH
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    set_colour_theme(Some("gruvbox")).expect("gruvbox is embedded");
    assert!(matches!(
        set_colour_theme(Some("no-such-theme")),
        Err(ThemeError::UnknownColourTheme(_))
    ));
    assert_eq!(colour_theme(), Some("gruvbox"));
    set_colour_theme(None).expect("the brand's colours");
}

#[test]
fn a_swatch_reads_the_themes_own_colours() {
    let brand = swatch(BRAND_COLOURS, true);
    let c = current().tokens(true).kit.c;
    assert_eq!(
        format!("{brand:?}"),
        format!("{:?}", [c.page, c.bg_base, c.bg_accent, c.text_base])
    );
    assert_ne!(
        format!("{:?}", swatch("solarized", true)),
        format!("{brand:?}")
    );
}
