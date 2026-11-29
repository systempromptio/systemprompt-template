//! Theme tokens in both variants: text levels in decreasing contrast on every
//! surface. The contrast floor itself is core's table, run in harness-ui-tests.

use systemprompt_harness_shared::Scheme;
use systemprompt_harness_theme::BrandTheme;
use systemprompt_harness_theme::systemprompt_theme::{ResolvedColor, contrast_ratio};
use systemprompt_harness_views::app::settings::UiSettings;
use systemprompt_harness_views::app::settings_store::{decode, encode};

use crate::TestResult;

#[test]
fn text_levels_keep_decreasing_contrast_on_every_surface_in_both_variants() {
    for theme in BrandTheme::all() {
        for (dark, roles) in [(false, &theme.source.light), (true, &theme.source.dark)] {
            let s = &roles.surface;
            let t = &roles.text;
            for (name, surface) in [
                ("app", s.app),
                ("panel", s.panel),
                ("raised", s.raised),
                ("sunken", s.sunken),
                ("hover", s.hover),
                ("selected", s.selected),
            ] {
                let on = |fg: ResolvedColor| contrast_ratio(fg.srgb, surface.srgb);
                let (primary, secondary, muted, disabled) =
                    (on(t.primary), on(t.secondary), on(t.muted), on(t.disabled));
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
