// DynWork's shell as the product draws it: the window's ground, the region
// cards on it and the inset between them resolve to the theme's own layout,
// corner and surface tokens, the glass and the opaque layers are told apart
// in both schemes, and the three-column frame draws under the brand.

use systemprompt_ui_views::components::theme::rune::Color;
use systemprompt_ui_views::components::theme::source::{
    Rgba, Role, SchemeName, SurfaceRole, contrast_ratio,
};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme};
use systemprompt_ui_views::frame::SizeClass;

use crate::common::{DESKTOP, Host, WIDE, find, frame_view, has, run};

const DYNWORK: Embedded = Embedded::Dynwork;
const SCHEMES: [(SchemeName, bool); 2] = [(SchemeName::Light, false), (SchemeName::Dark, true)];

fn theme() -> &'static UiTheme {
    UiTheme::embedded(DYNWORK)
}

fn surface(scheme: SchemeName, role: SurfaceRole) -> Rgba {
    theme()
        .resolved()
        .scheme(scheme)
        .get(Role::Surface(role))
        .srgb
}

fn near(colour: Rgba, expected: u8, case: &str) {
    for channel in [colour.r, colour.g, colour.b] {
        assert!(
            channel.abs_diff(expected) <= 2,
            "{case}: {colour:?} is not grey {expected}"
        );
    }
}

fn host(size: SizeClass, sidebar: bool, pane: bool, dark: bool) -> Host {
    let mut host = Host::new(DYNWORK, dark);
    host.size = size;
    host.open = sidebar;
    host.pane = pane;
    host
}

#[test]
fn the_window_ground_is_the_neutral_grey_of_the_spec_in_each_scheme() {
    near(
        surface(SchemeName::Light, SurfaceRole::App),
        237,
        "light window",
    );
    near(
        surface(SchemeName::Dark, SurfaceRole::App),
        10,
        "dark window",
    );
}

// Why: the glass case. Over a live system material the window and the chrome
// clear to nothing and the material shows; every content layer over it is
// an opaque fill, and a transient surface keeps most of its fill over a
// blur, so no text behind it stays legible.
#[test]
fn the_glass_and_the_opaque_layers_are_told_apart_in_both_schemes() {
    for (_, dark) in SCHEMES {
        let t = theme().tokens(dark);
        let m = &t.material;
        assert_eq!(m.ground, Color::TRANSPARENT, "dark {dark}: the ground");
        assert_eq!(m.surface, t.kit.c.bg_base, "dark {dark}: the content fill");
        assert!((m.surface.a - 1.0).abs() < 1e-6, "dark {dark}: not opaque");
        assert!(m.overlay_tint > 0.5 && m.overlay_tint < 1.0, "dark {dark}");
        assert!(m.overlay_blur > 0.0, "dark {dark}");
        assert!(m.overlay_radius > 0.0, "dark {dark}");
    }
}

// Why: DynWork's regions are cards on the window: the panel surface over the
// app ground, told apart by tone in light and in dark, with the card corner
// of 16 and a one point hairline for the line around it.
#[test]
fn a_region_card_is_the_panel_over_the_ground_with_the_card_corner() {
    for (scheme, dark) in SCHEMES {
        let ground = surface(scheme, SurfaceRole::App);
        let card = surface(scheme, SurfaceRole::Panel);
        assert_ne!((card.r, card.g, card.b), (ground.r, ground.g, ground.b));
        let apart = contrast_ratio(card, ground);
        assert!(
            apart > 1.05,
            "{scheme}: the card is {apart:.3} off the ground"
        );
        let t = theme().tokens(dark);
        assert_eq!(t.corners.get("card"), Some(&[16.0; 4]), "{scheme}");
        assert_eq!(t.corners.get("dialog"), Some(&[20.0; 4]), "{scheme}");
        assert!(
            t.layout.hairline > 0.0 && t.layout.hairline <= 1.0,
            "{scheme}"
        );
    }
}

#[test]
fn the_region_inset_is_the_six_point_step_of_the_space_scale() {
    for (_, dark) in SCHEMES {
        let space = &theme().tokens(dark).layout.space;
        assert!((space.sm - 6.0).abs() < 1e-6, "dark {dark}: {}", space.sm);
        assert!(space.xs < space.sm && space.sm < space.md);
    }
}

#[test]
fn the_three_columns_draw_in_order_under_the_dynwork_brand() {
    for dark in [false, true] {
        for (size, window) in [(SizeClass::Regular, DESKTOP), (SizeClass::Wide, WIDE)] {
            let rt = run(host(size, true, true, dark), frame_view, window);
            let case = format!("{size:?} dark {dark}");
            for key in ["column-sidebar", "column-chat", "column-pane"] {
                assert!(has(&rt, key), "{case}: no {key}");
            }
            let sidebar = find(&rt, "column-sidebar");
            let chat = find(&rt, "column-chat");
            let pane = find(&rt, "column-pane");
            assert!(
                sidebar.rect[0] + sidebar.rect[2] <= chat.rect[0] + 0.5,
                "{case}"
            );
            assert!(chat.rect[0] + chat.rect[2] <= pane.rect[0] + 0.5, "{case}");
            assert!(pane.rect[0] + pane.rect[2] <= window.0 + 0.5, "{case}");
        }
    }
}
