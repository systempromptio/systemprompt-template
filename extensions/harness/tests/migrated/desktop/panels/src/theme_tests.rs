//! Theme tokens in both variants: text levels in decreasing contrast on every
//! surface, and one focus-ring token per variant.

use systemprompt_harness_shared::Scheme;
use systemprompt_harness_theme::{BrandTheme, contrast_ratio};
use systemprompt_harness_views::app::settings::UiSettings;
use systemprompt_harness_views::app::settings_store::{decode, encode};

use crate::TestResult;

#[test]
fn text_levels_keep_decreasing_contrast_on_every_surface_in_both_variants() {
    for theme in BrandTheme::all() {
        for dark in [false, true] {
            let palette = theme.palette(dark);
            for (name, surface) in palette.text_surfaces() {
                let primary = contrast_ratio(palette.text.primary, surface);
                let secondary = contrast_ratio(palette.text.secondary, surface);
                let muted = contrast_ratio(palette.text.muted, surface);
                let disabled = contrast_ratio(palette.text.disabled, surface);
                assert!(
                    primary >= secondary && secondary >= muted && muted >= disabled,
                    "{} dark={dark} on {name}: {primary} {secondary} {muted} {disabled}",
                    theme.id
                );
            }
        }
    }
}

#[test]
fn the_focus_ring_stands_out_from_the_window_base_in_both_variants() {
    for theme in BrandTheme::all() {
        for dark in [false, true] {
            let palette = theme.palette(dark);
            assert!(
                contrast_ratio(palette.border.focus, palette.surface.app) >= 3.0,
                "{} dark={dark}",
                theme.id
            );
        }
    }
}

#[test]
fn a_chosen_scheme_is_stored_by_its_key_and_an_unknown_one_reads_as_system() -> TestResult {
    assert_eq!(UiSettings::default().scheme(), Scheme::System);
    for scheme in Scheme::ALL {
        assert_eq!(Scheme::from_key(scheme.key()), Some(scheme));
        let mut settings = UiSettings::default();
        settings.set_scheme(scheme);
        let back = decode(&encode(&settings)?)?;
        assert_eq!(back.scheme(), scheme);
    }
    assert_eq!(decode(br#"{"scheme":"sepia"}"#)?.scheme(), Scheme::System);
    Ok(())
}
