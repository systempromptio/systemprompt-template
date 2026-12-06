// The product's identity in its own theme: the brand's name is
// systemprompt.io in lower case, no embedded declaration carries another
// spelling, the shipped brand is its own (not DynWork's violet or its
// Readex Pro face), and no two embedded brands share an id, a name or a
// declaration.
#![cfg(test)]

use systemprompt_ui_theme::source::{AccentRole, Role, SchemeName};
use systemprompt_ui_theme::{Embedded, UiTheme};

const DYNWORK_VIOLET: [u8; 3] = [149, 28, 243];
const APART: u8 = 40;
const MISSPELT: [&str; 3] = ["SystemPrompt", "System Prompt", "Systemprompt"];

fn fill(scheme: SchemeName) -> [u8; 3] {
    let colour = UiTheme::embedded(Embedded::Systemprompt)
        .resolved()
        .scheme(scheme)
        .get(Role::Accent(AccentRole::Fill))
        .srgb;
    [colour.r, colour.g, colour.b]
}

#[test]
fn the_product_brand_is_systemprompt_io_in_lower_case() {
    let theme = UiTheme::embedded(Embedded::Systemprompt);
    assert_eq!(theme.id(), "systemprompt");
    assert_eq!(theme.name(), "systemprompt.io");
    assert_eq!(
        Embedded::from_id("systemprompt"),
        Some(Embedded::Systemprompt)
    );
}

#[test]
fn the_house_brand_is_the_first_embedded_one() {
    assert_eq!(Embedded::ALL.first(), Some(&Embedded::Systemprompt));
}

#[test]
fn no_declaration_spells_the_brand_another_way() {
    for brand in Embedded::ALL {
        let text = brand.declaration();
        for spelling in MISSPELT {
            assert!(
                !text.contains(spelling),
                "{} spells the brand {spelling}",
                brand.id()
            );
        }
    }
}

#[test]
fn the_product_theme_and_graphite_carry_nothing_of_dynwork() {
    for brand in [Embedded::Systemprompt, Embedded::Graphite] {
        assert!(
            !brand.declaration().to_lowercase().contains("dynwork"),
            "{} names DynWork",
            brand.id()
        );
    }
}

#[test]
fn the_product_accent_is_not_dynworks_violet_in_either_scheme() {
    for scheme in [SchemeName::Light, SchemeName::Dark] {
        let got = fill(scheme);
        let apart = got
            .into_iter()
            .zip(DYNWORK_VIOLET)
            .map(|(a, b)| a.abs_diff(b))
            .max()
            .unwrap_or_default();
        assert!(apart >= APART, "{scheme}: {got:?} is DynWork's violet");
    }
}

#[test]
fn the_product_draws_its_own_faces_not_readex_pro() {
    let theme = UiTheme::embedded(Embedded::Systemprompt);
    let (ui, _) = theme.families();
    assert!(!ui.contains("Readex"), "{ui}");
    assert!(
        !theme.brand_family().contains("Readex"),
        "{}",
        theme.brand_family()
    );
    assert_ne!(theme.fonts().len(), 0);
}

#[test]
fn no_two_embedded_brands_share_an_id_a_name_or_a_declaration() {
    let themes: Vec<_> = Embedded::ALL
        .iter()
        .map(|b| UiTheme::embedded(*b))
        .collect();
    for (i, one) in themes.iter().enumerate() {
        for two in themes.iter().skip(i + 1) {
            assert_ne!(one.id(), two.id());
            assert_ne!(one.name(), two.name());
            assert_ne!(one.digest(), two.digest());
        }
    }
}
