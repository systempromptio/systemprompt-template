// DynWork's look as the product's own declaration states it: the kit's
// pill, button text, focus spread and press scale, read from
// themes/dynwork/theme.json through the loader; and the theme's colours (the
// roles' contrast, the brand's tones, the user bubble's named role mix).
#![cfg(test)]

use std::path::PathBuf;

use serde_json::Value;
use systemprompt_ui_theme::source::{
    AA_LARGE, AA_TEXT, AccentRole, BorderRole, ContrastPair, PairKind, Rgba, Role, SchemeName,
    SurfaceRole, TextRole, contrast_ratio, measure, validate,
};
use systemprompt_ui_theme::{BRAND_COLOURS, Embedded, UiTheme, colour_themes};

const SCHEMES: [(SchemeName, bool); 2] = [(SchemeName::Light, false), (SchemeName::Dark, true)];

fn path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes/dynwork/theme.json")
}

fn declaration() -> Value {
    let text = std::fs::read_to_string(path()).expect("the dynwork declaration reads");
    serde_json::from_str(&text).expect("the dynwork declaration parses")
}

fn number(value: &Value) -> f64 {
    value
        .as_f64()
        .unwrap_or_else(|| panic!("{value} is not a number"))
}

fn corners(value: &Value) -> Vec<f64> {
    value
        .as_array()
        .unwrap_or_else(|| panic!("{value} is not four corners"))
        .iter()
        .map(number)
        .collect()
}

fn dynwork() -> &'static UiTheme {
    UiTheme::embedded(Embedded::Dynwork)
}

const fn bytes(colour: Rgba) -> [u8; 3] {
    [colour.r, colour.g, colour.b]
}

fn near(actual: [u8; 3], expected: [u8; 3], case: &str) {
    for (a, e) in actual.into_iter().zip(expected) {
        assert!(a.abs_diff(e) <= 2, "{case}: {actual:?} is not {expected:?}");
    }
}

fn extra(dark: bool, name: &str) -> Rgba {
    let resolved = dynwork().resolved();
    let map = if dark {
        &resolved.extras.dark
    } else {
        &resolved.extras.light
    };
    map.iter()
        .find(|(key, _)| key.as_str() == name)
        .map_or_else(
            || panic!("no extra named {name} (dark {dark})"),
            |(_, colour)| colour.srgb,
        )
}

fn role(scheme: SchemeName, role: Role) -> Rgba {
    dynwork().resolved().scheme(scheme).get(role).srgb
}

#[test]
fn the_file_on_disk_loads_to_the_embedded_theme() {
    let loaded = UiTheme::load(&path()).expect("the declaration loads");
    assert_eq!(loaded.id(), "dynwork");
    assert_eq!(loaded.digest(), dynwork().digest());
}

#[test]
fn buttons_are_pills_at_twelve_and_a_half_regular() {
    let d = declaration();
    assert_eq!(corners(&d["radius_extra"]["pill"]), [100.0; 4]);
    assert_eq!(corners(&d["corners"]["control"]), [100.0; 4]);
    assert_eq!(d["shapes"]["control"], "control");
    assert!((number(&d["type"]["extra_sizes"]["btn"]) - 12.5).abs() < 1e-9);
    assert!((number(&d["type"]["extra_sizes"]["chip-ui"]) - 12.5).abs() < 1e-9);
    assert!((number(&d["type"]["weights"]["normal"]) - 400.0).abs() < 1e-9);
}

#[test]
fn a_press_scales_to_96_hundredths_and_an_overlay_opens_from_95() {
    let metrics = &declaration()["metrics"];
    assert!((number(&metrics["press_scale"]) - 0.96).abs() < 1e-9);
    assert!((number(&metrics["overlay_scale"]) - 0.95).abs() < 1e-9);
}

// Why: DynWork's focus ring is 2 px wide and sits 2 px off the control; the
// declaration carries the pair as one 4 px spread in the accent's ring
// colour, and the focus border is the brand's violet in both schemes.
#[test]
fn the_focus_ring_and_its_offset_are_one_four_point_spread_in_the_accent() {
    let d = declaration();
    let layers = d["shadows"]["focus"].as_array().expect("a focus shadow");
    assert_eq!(layers.len(), 1);
    assert!((number(&layers[0]["spread"]) - 4.0).abs() < 1e-9);
    assert!(number(&layers[0]["blur"]).abs() < 1e-9);
    assert_eq!(layers[0]["color"]["extra"], "dw-sh-focus");
    for (scheme, _) in SCHEMES {
        let focus = role(scheme, Role::Border(BorderRole::Focus));
        let accent = role(scheme, Role::Accent(AccentRole::Base));
        assert_eq!(bytes(focus), bytes(accent), "{scheme}");
    }
}

#[test]
fn a_filled_button_reads_white_on_the_violet_in_both_schemes() {
    for (scheme, _) in SCHEMES {
        let fill = role(scheme, Role::Accent(AccentRole::Fill));
        let ink = role(scheme, Role::Text(TextRole::OnAccent));
        near(bytes(fill), [149, 28, 243], &format!("{scheme} fill"));
        near(bytes(ink), [255, 255, 255], &format!("{scheme} ink"));
        let ratio = contrast_ratio(ink, fill);
        assert!(ratio >= AA_TEXT, "{scheme}: {ratio:.2}");
    }
}

#[test]
fn the_destructive_fill_is_the_spec_red_in_both_schemes() {
    for (_, dark) in SCHEMES {
        near(
            bytes(extra(dark, "dw-danger-solid")),
            [229, 52, 58],
            "danger",
        );
    }
}

#[test]
fn every_colour_theme_clears_contrast_over_the_dynwork_brand() {
    let app = Role::Surface(SurfaceRole::App);
    let pair = |fg, kind| ContrastPair { fg, bg: app, kind };
    let checks = [
        (pair(Role::Text(TextRole::Primary), PairKind::Text), AA_TEXT),
        (pair(Role::Text(TextRole::Muted), PairKind::Text), AA_LARGE),
    ];
    let ids = colour_themes()
        .iter()
        .map(|theme| theme.id)
        .filter(|id| *id != BRAND_COLOURS);
    for id in ids {
        let theme = dynwork()
            .coloured(id)
            .unwrap_or_else(|e| panic!("{id} over dynwork: {e}"));
        assert!(validate(theme.resolved()).is_clean(), "{id} has violations");
        for scheme in [SchemeName::Light, SchemeName::Dark] {
            for (check, floor) in &checks {
                let ratio = measure(theme.resolved().scheme(scheme), *check);
                assert!(ratio >= *floor, "{id} {scheme}: {ratio:.2}");
            }
        }
    }
}

// Why: DynWork's chosen tones: ink and violet in light, white and a lifted
// violet in dark; text reads at the ratios its theme test demands (7 for the
// primary text, 4.5 for the muted, 3 for the accent) on the window ground.
#[test]
fn the_brand_roles_keep_the_dynwork_tones_and_their_contrast() {
    let cases = [
        (
            SchemeName::Light,
            [5, 5, 67],
            [237, 237, 237],
            [149, 28, 243],
        ),
        (
            SchemeName::Dark,
            [255, 255, 255],
            [10, 10, 10],
            [183, 109, 255],
        ),
    ];
    for (scheme, ink, ground, accent) in cases {
        let app = role(scheme, Role::Surface(SurfaceRole::App));
        near(bytes(app), ground, &format!("{scheme} window"));
        let primary = role(scheme, Role::Text(TextRole::Primary));
        near(bytes(primary), ink, &format!("{scheme} ink"));
        near(
            bytes(role(scheme, Role::Text(TextRole::Accent))),
            accent,
            &format!("{scheme} accent text"),
        );
        for (name, text, floor) in [
            ("primary", Role::Text(TextRole::Primary), 7.0),
            ("secondary", Role::Text(TextRole::Secondary), AA_TEXT),
            ("muted", Role::Text(TextRole::Muted), AA_TEXT),
            ("accent", Role::Text(TextRole::Accent), AA_LARGE),
        ] {
            for surface in [SurfaceRole::App, SurfaceRole::Panel, SurfaceRole::Raised] {
                let ratio =
                    contrast_ratio(role(scheme, text), role(scheme, Role::Surface(surface)));
                assert!(ratio >= floor, "{scheme} {name} on {surface:?}: {ratio:.2}");
            }
        }
    }
}

// Why: the user's bubble is a named role mix, not a colour of its own: the
// inverse of the page (ink on light, white on dark) with the inverse text
// over it.
#[test]
fn the_user_bubble_role_exists_contrasts_with_its_text_and_stands_off_the_page() {
    let d = declaration();
    for (scheme, dark) in SCHEMES {
        let side = if dark { "dark" } else { "light" };
        let extras = &d["extras"][side];
        assert_eq!(extras["dw-user-bubble"]["extra"], "dw-inverse-bg", "{side}");
        assert_eq!(
            extras["dw-user-bubble-fg"]["extra"], "dw-inverse-fg",
            "{side}"
        );
        let bubble = extra(dark, "dw-user-bubble");
        let ink = extra(dark, "dw-user-bubble-fg");
        let text = contrast_ratio(ink, bubble);
        assert!(text >= AA_TEXT, "{side}: the bubble's text is {text:.2}");
        for surface in [SurfaceRole::App, SurfaceRole::Panel] {
            let apart = contrast_ratio(bubble, role(scheme, Role::Surface(surface)));
            assert!(
                apart >= AA_LARGE,
                "{side}: the bubble on {surface:?} is {apart:.2}"
            );
        }
    }
    assert_eq!(
        corners(&d["radius_extra"]["bubble"]),
        [20.0, 20.0, 6.0, 20.0]
    );
    assert_eq!(corners(&d["corners"]["bubble"]), [20.0, 20.0, 6.0, 20.0]);
}
