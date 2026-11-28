//! Theme tokens in both variants: text levels in decreasing contrast on every
//! surface, and one focus-ring token per variant.

use systemprompt_harness_theme::{BrandTheme, contrast_ratio};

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
