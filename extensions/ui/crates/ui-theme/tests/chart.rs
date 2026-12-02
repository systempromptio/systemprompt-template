//! The chart series palette holds up over every brand and every colour
//! theme in both schemes: eight colours, each reading against the panel as
//! a graphic, and no two alike.
#![expect(clippy::panic, reason = "a test helper fails by panicking")]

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
