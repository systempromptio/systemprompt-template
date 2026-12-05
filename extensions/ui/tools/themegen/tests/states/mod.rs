//! The supplementary state table, run beside core's contrast pairs for every
//! theme in both schemes: the hover, press and selected layers and the
//! hover and selected surfaces stand apart from the grounds they sit on (a
//! step in `OKLab`, so an accent tint counts as well as a lightness step);
//! the hairlines show on the page and on a card; the focus ring reads on the
//! hover and selected surfaces; primary and secondary text read on the
//! selected layer over the page and a card; disabled text keeps a floor; the
//! control edge reads on the page; the placeholder reads on a hovered field.
//! A pair core's table also measures honours the theme's own waiver. A
//! shortfall a brand ships knowingly sits in `KNOWN` with its measured floor;
//! an entry that now passes, falls under its floor or matches nothing fails.

mod known;
mod paint;

use systemprompt_theme_decl::{
    ResolvedColor, Scheme, SchemeName, ThemeDecl, contrast_ratio, resolve,
};

use self::known::KNOWN;
use self::paint::{colour, ground, painted, role, step};
use crate::support::read;
use crate::theme_files;

const HOVER_STEP: f64 = 0.035;
const PRESS_STEP: f64 = 0.05;
const SELECTED_STEP: f64 = 0.04;
const SURFACE_HOVER_STEP: f64 = 0.03;
const HAIRLINE: f64 = 1.3;
const NON_TEXT: f64 = 3.0;
const TEXT: f64 = 4.5;
const DISABLED_FLOOR: f64 = 2.0;

struct Measured {
    scheme: SchemeName,
    name: String,
    value: f64,
    floor: f64,
    waived: bool,
}

// Why: Every row of the table in one scheme, before KNOWN is applied.
fn measure(
    decl: &ThemeDecl,
    scheme: SchemeName,
    colours: &Scheme<ResolvedColor>,
) -> Result<Vec<Measured>, String> {
    let mut rows = Vec::new();
    let mut push = |name: String, value: f64, floor: f64, waived: bool| {
        rows.push(Measured {
            scheme,
            name,
            value,
            floor,
            waived,
        });
    };
    let waived = |fg: &str, bg: &str, value: f64| -> Result<bool, String> {
        let (fg, bg) = (role(fg)?, role(bg)?);
        Ok(decl
            .waivers
            .iter()
            .any(|w| w.scheme == scheme && w.fg == fg && w.bg == bg && value >= w.floor))
    };
    let contrast = |fg: &str, bg: &str| -> Result<f64, String> {
        Ok(contrast_ratio(colour(colours, fg)?, ground(colours, bg)?))
    };
    for on in ["surface.app", "surface.raised"] {
        let base = ground(colours, on)?;
        for (layer, floor) in [
            ("interaction.hover", HOVER_STEP),
            ("interaction.press", PRESS_STEP),
            ("interaction.selected", SELECTED_STEP),
            ("surface.hover", SURFACE_HOVER_STEP),
        ] {
            let value = step(painted(colours, layer, on)?, base);
            push(format!("{layer} step on {on}"), value, floor, false);
        }
        for (fg, floor) in [
            ("border.divider", HAIRLINE),
            ("border.subtle", HAIRLINE),
            ("text.disabled", DISABLED_FLOOR),
        ] {
            push(format!("{fg} on {on}"), contrast(fg, on)?, floor, false);
        }
        let selected = painted(colours, "interaction.selected", on)?;
        for fg in ["text.primary", "text.secondary"] {
            let value = contrast_ratio(colour(colours, fg)?, selected);
            push(
                format!("{fg} on interaction.selected over {on}"),
                value,
                TEXT,
                false,
            );
        }
    }
    let selected = step(
        ground(colours, "surface.selected")?,
        ground(colours, "surface.app")?,
    );
    push(
        "surface.selected step on surface.app".to_owned(),
        selected,
        SELECTED_STEP,
        false,
    );
    for (fg, bg, floor) in [
        ("border.focus", "surface.hover", NON_TEXT),
        ("border.focus", "surface.selected", NON_TEXT),
        ("control.border", "surface.app", NON_TEXT),
        ("control.placeholder", "surface.hover", TEXT),
    ] {
        let value = contrast(fg, bg)?;
        push(
            format!("{fg} on {bg}"),
            value,
            floor,
            waived(fg, bg, value)?,
        );
    }
    Ok(rows)
}

const fn scheme_name(scheme: SchemeName) -> &'static str {
    match scheme {
        SchemeName::Light => "light",
        SchemeName::Dark => "dark",
    }
}

fn key(theme: &str, scheme: &str, name: &str) -> String {
    format!("{theme} {scheme}: {name}")
}

fn known(at: &str) -> Option<f64> {
    KNOWN
        .iter()
        .find(|(theme, scheme, name, _, _)| key(theme, scheme, name) == at)
        .map(|(_, _, _, floor, _)| *floor)
}

#[test]
fn every_theme_keeps_its_states_apart() -> Result<(), String> {
    let mut problems = Vec::new();
    let mut used = Vec::new();
    for path in theme_files()? {
        let decl: ThemeDecl =
            serde_json::from_str(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
        let theme = resolve(&decl).map_err(|e| format!("{}: {e}", path.display()))?;
        let id = decl.id.as_str().to_owned();
        for scheme in [SchemeName::Light, SchemeName::Dark] {
            for row in measure(&decl, scheme, theme.scheme(scheme))? {
                let at = key(&id, scheme_name(row.scheme), &row.name);
                match known(&at) {
                    Some(floor) => {
                        used.push(at.clone());
                        if row.value >= row.floor {
                            problems.push(format!(
                                "{at} passes at {:.3}, drop its KNOWN entry",
                                row.value
                            ));
                        } else if row.value < floor {
                            problems.push(format!(
                                "{at} is {:.3}, under its KNOWN floor {floor}",
                                row.value
                            ));
                        }
                    },
                    None if row.value < row.floor && !row.waived => {
                        problems.push(format!("{at} is {:.3}, needs {}", row.value, row.floor));
                    },
                    None => {},
                }
            }
        }
    }
    for (theme, scheme, name, _, _) in KNOWN {
        if !used.contains(&key(theme, scheme, name)) {
            problems.push(format!("KNOWN {theme} {scheme}: {name} matches no row"));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}
