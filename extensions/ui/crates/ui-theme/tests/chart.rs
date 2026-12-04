//! The chart series palette holds up over every brand and every colour
//! theme in both schemes: eight colours, each reading against the panel as
//! a graphic, no two alike, and each series the same hue in light and dark.
#![cfg(test)]

use systemprompt_ui_theme::rune::Color;
use systemprompt_ui_theme::{BRAND_COLOURS, CHART_SERIES, Embedded, UiTheme, colour_themes};

const NON_TEXT: f32 = 3.0;
// Why: the least Oklab distance two series keep; ui-theme takes 0.1 where
// the roles allow and never goes below 0.05 for the embedded themes.
const APART: f32 = 0.05;

fn ratio(fg: Color, bg: Color) -> f32 {
    let (a, b) = (fg.luminance(), bg.luminance());
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn distance(x: Color, y: Color) -> f32 {
    let ([l1, a1, b1, _], [l2, a2, b2, _]) = (x.to_oklab(), y.to_oklab());
    (l1 - l2).hypot(a1 - a2).hypot(b1 - b2)
}

fn each(mut check: impl FnMut(&str, &[Color; CHART_SERIES], Color)) {
    for brand in Embedded::ALL {
        let own = UiTheme::embedded(brand);
        for choice in colour_themes() {
            let theme = if choice.id == BRAND_COLOURS {
                own
            } else {
                own.coloured(choice.id)
                    .unwrap_or_else(|e| panic!("{} over {}: {e}", choice.id, brand.id()))
            };
            for dark in [false, true] {
                let t = theme.tokens(dark);
                let at = format!(
                    "{} over {} {}",
                    choice.id,
                    brand.id(),
                    if dark { "dark" } else { "light" }
                );
                check(&at, &t.chart.series, t.kit.c.bg_base);
            }
        }
    }
}

#[test]
fn every_series_reads_against_the_panel() {
    let mut low = Vec::new();
    each(|at, series, panel| {
        for (i, colour) in series.iter().enumerate() {
            let got = ratio(*colour, panel);
            if got < NON_TEXT - 0.01 {
                low.push(format!("{at}: series {i} is {got:.2}"));
            }
        }
    });
    assert!(low.is_empty(), "{}", low.join("\n"));
}

#[test]
fn no_two_series_are_alike() {
    let mut close = Vec::new();
    each(|at, series, _| {
        for (i, x) in series.iter().enumerate() {
            for (j, y) in series.iter().enumerate().skip(i + 1) {
                let got = distance(*x, *y);
                if got < APART {
                    close.push(format!("{at}: series {i} and {j} are {got:.3} apart"));
                }
            }
        }
    });
    assert!(close.is_empty(), "{}", close.join("\n"));
}

// Why: a series may lighten or darken between schemes but turns no more
// than the accent it is anchored on does between them; the tolerance
// covers the gamut's pull, and a colour this grey has no hue to keep.
const SAME_HUE: f32 = 0.2;
const GREY: f32 = 0.02;

fn hue(c: Color) -> Option<f32> {
    let [_, a, b, _] = c.to_oklab();
    (a.hypot(b) >= GREY).then(|| b.atan2(a))
}

fn turn(x: f32, y: f32) -> f32 {
    let d = (x - y).rem_euclid(std::f32::consts::TAU);
    d.min(std::f32::consts::TAU - d)
}

#[test]
fn each_series_keeps_its_hue_across_light_and_dark() {
    let mut turned = Vec::new();
    for brand in Embedded::ALL {
        let own = UiTheme::embedded(brand);
        for choice in colour_themes() {
            let theme = if choice.id == BRAND_COLOURS {
                own
            } else {
                own.coloured(choice.id)
                    .unwrap_or_else(|e| panic!("{} over {}: {e}", choice.id, brand.id()))
            };
            let (lt, dt) = (theme.tokens(false), theme.tokens(true));
            let drift = match (hue(lt.kit.c.border_active), hue(dt.kit.c.border_active)) {
                (Some(x), Some(y)) => turn(x, y),
                _ => 0.0,
            };
            let pairs = lt.chart.series.iter().zip(dt.chart.series.iter());
            for (i, (x, y)) in pairs.enumerate() {
                let (Some(x), Some(y)) = (hue(*x), hue(*y)) else {
                    continue;
                };
                let d = turn(x, y);
                if (d - drift).abs() > SAME_HUE {
                    turned.push(format!(
                        "{} over {}: series {i} turns {d:.2} rad, the accent {drift:.2}",
                        choice.id,
                        brand.id()
                    ));
                }
            }
        }
    }
    assert!(turned.is_empty(), "{}", turned.join("\n"));
}
