//! The `DynWork` declaration pins the values `DynWork`'s own tests pin
//! (`dynwork/packages/ui/test/{tokens,kit,motion,fonts,theme,shell,
//! conversation}.test.ts`): the colours of both schemes, the inverse bubble and
//! toasts, the gradient, the fonts and their licences, the radii, the kit
//! metrics and the motion.

use std::fs;

use systemprompt_theme_decl::{ResolvedTheme, Role, SchemeName, resolve};

use crate::support::{load_theme, themes_dir};

fn theme() -> Result<ResolvedTheme, String> {
    resolve(&load_theme("dynwork")?).map_err(|e| e.to_string())
}

fn role(t: &ResolvedTheme, scheme: SchemeName, name: &str) -> Result<String, String> {
    let role: Role = name.parse().map_err(|e| format!("no role {name}: {e:?}"))?;
    Ok(t.scheme(scheme).get(role).srgb.hex())
}

fn extra(t: &ResolvedTheme, scheme: SchemeName, name: &str) -> Result<String, String> {
    let extras = match scheme {
        SchemeName::Light => &t.extras.light,
        SchemeName::Dark => &t.extras.dark,
    };
    extras
        .iter()
        .find(|(key, _)| key.as_str() == name)
        .map(|(_, color)| color.srgb.hex())
        .ok_or_else(|| format!("no extra {name}"))
}

fn pins() -> Result<Vec<(String, String, String, String)>, String> {
    let text =
        fs::read_to_string(themes_dir().join("dynwork/pins.tsv")).map_err(|e| e.to_string())?;
    Ok(text
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut cells = line.split('\t').map(str::to_owned);
            Some((cells.next()?, cells.next()?, cells.next()?, cells.next()?))
        })
        .collect())
}

fn scheme(name: &str) -> SchemeName {
    if name == "dark" {
        SchemeName::Dark
    } else {
        SchemeName::Light
    }
}

#[test]
fn colours_are_the_pinned_spec_values() -> Result<(), String> {
    let t = theme()?;
    let mut seen = 0;
    for (kind, at, name, value) in pins()? {
        let got = match kind.as_str() {
            "role" => role(&t, scheme(&at), &name)?,
            "extra" => extra(&t, scheme(&at), &name)?,
            _ => continue,
        };
        assert_eq!(got, value, "{at} {name}");
        seen += 1;
    }
    assert!(seen > 0, "no colour pins were read");
    Ok(())
}

#[test]
fn brand_gradient_runs_at_45_degrees_violet_to_orange() -> Result<(), String> {
    let decl = load_theme("dynwork")?;
    for gradients in [&decl.gradients.light, &decl.gradients.dark] {
        let brand = gradients
            .iter()
            .find(|(key, _)| key.as_str() == "brand-gradient")
            .map(|(_, g)| g)
            .ok_or("no brand-gradient")?;
        assert!((brand.angle - 45.0).abs() < f64::EPSILON);
        let at: Vec<Option<f64>> = brand.stops.iter().map(|s| s.at).collect();
        assert_eq!(at, vec![Some(0.0), Some(60.0), Some(100.0)]);
    }
    Ok(())
}

#[test]
fn fonts_are_bundled_with_their_licences() -> Result<(), String> {
    let decl = load_theme("dynwork")?;
    assert_eq!(
        decl.ty.families.ui.first().map(String::as_str),
        Some("Readex Pro")
    );
    assert_eq!(
        decl.ty.families.mono.first().map(String::as_str),
        Some("JetBrains Mono")
    );
    for (dir, file) in [
        ("ReadexPro", "ReadexPro.ttf"),
        ("JetBrainsMono", "JetBrainsMono.ttf"),
    ] {
        let base = themes_dir().join("dynwork/fonts").join(dir);
        let licence = fs::read_to_string(base.join("OFL")).map_err(|e| e.to_string())?;
        assert!(licence.contains("SIL OPEN FONT LICENSE"), "{dir}");
        assert!(base.join(file).is_file(), "{dir}/{file}");
    }
    Ok(())
}

#[test]
fn radii_and_kit_metrics_are_the_spec_values() -> Result<(), String> {
    let decl = load_theme("dynwork")?;
    let r = |name: &str| {
        decl.radius_extra
            .iter()
            .find(|(k, _)| k.as_str() == name)
            .map(|(_, c)| c.0)
    };
    assert_eq!(r("pill"), Some([100.0; 4]));
    assert_eq!(r("card"), Some([16.0; 4]));
    assert_eq!(r("dialog"), Some([20.0; 4]));
    assert_eq!(r("field"), Some([12.0; 4]));
    assert_eq!(r("item"), Some([10.0; 4]));
    assert_eq!(r("bubble"), Some([20.0, 20.0, 6.0, 20.0]));
    assert_eq!(decl.metrics.sidebar_width, Some(236.0));
    assert_eq!(decl.metrics.reading_width, Some(680.0));
    assert_eq!(decl.metrics.compact_below, Some(768.0));
    Ok(())
}

#[test]
fn motion_is_the_spec_timing() -> Result<(), String> {
    let decl = load_theme("dynwork")?;
    let d = |name: &str| {
        decl.motion
            .durations
            .iter()
            .find(|(k, _)| k.as_str() == name)
            .map(|(_, v)| *v)
    };
    assert_eq!(d("fast"), Some(140.0));
    assert_eq!(d("base"), Some(180.0));
    assert_eq!(d("menu"), Some(240.0));
    assert_eq!(d("panel"), Some(300.0));
    assert_eq!(d("switch"), Some(220.0));
    assert_eq!(d("pop"), Some(420.0));
    assert!((decl.motion.springs.control.duration - 0.22).abs() < 1e-9);
    Ok(())
}
