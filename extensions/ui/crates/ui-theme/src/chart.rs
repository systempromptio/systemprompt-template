//! The chart series palette: eight categorical colours per scheme for a
//! chart's bars, lines and slices. The declaration has no chart group, so
//! the palette turns from the accent: series 0 takes the accent's hue and
//! each later series a fixed turn of the Oklab hue wheel from it, at one
//! chroma. Only lightness (and chroma, where the gamut runs out) adapts to
//! the scheme, moved until the colour reads against the panel as a graphic
//! (WCAG 1.4.11), so a series keeps its hue across light and dark.

use std::f32::consts::TAU;

use rune::Color;
use rune_kit::Kit;

// Why: how many series colours a scheme carries; series past the last
// repeat from the first.
pub const CHART_SERIES: usize = 8;

/// A chart's series colours for one scheme, in the order series take them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChartColors {
    pub series: [Color; CHART_SERIES],
}

impl ChartColors {
    // Why: the colour of series `i`, cycling past the last.
    #[must_use]
    pub const fn at(&self, i: usize) -> Color {
        self.series[i % CHART_SERIES]
    }
}

// Why: a series is a graphic against the panel, WCAG 1.4.11's 3:1.
const NON_TEXT: f32 = 3.0;
// Why: eighths of the wheel visited three at a time, so consecutive series
// land far apart.
const SERIES_STRIDE: usize = 3;
// Why: one chroma for every series and scheme, reduced only where the
// gamut cannot hold it at the lightness the panel needs.
const CHROMA: f32 = 0.13;
const CHROMA_STEP: f32 = 0.005;
// Why: an accent this grey has no hue to turn from, so the wheel starts at
// a fixed blue instead.
const GREY: f32 = 0.02;
const GREY_HUE: f32 = 4.36;
// Why: a panel brighter than this is a light scheme, where series darken
// from a mid lightness; on a dark panel they lighten from it.
const LIGHT_PANEL: f32 = 0.18;
const START_LIGHT: f32 = 0.62;
const START_DARK: f32 = 0.72;
const LIGHTNESS_STEPS: u16 = 100;

pub(crate) fn chart_colors(kit: &Kit) -> ChartColors {
    let c = &kit.c;
    ChartColors {
        series: palette(c.bg_base, c.border_active),
    }
}

fn palette(surface: Color, accent: Color) -> [Color; CHART_SERIES] {
    let surface = surface.alpha(1.0);
    let hue = anchor_hue(accent);
    let light = surface.luminance() > LIGHT_PANEL;
    std::array::from_fn(|i| {
        let turn = TAU * ((i * SERIES_STRIDE) % CHART_SERIES) as f32 / CHART_SERIES as f32;
        reading(hue + turn, surface, light)
    })
}

fn anchor_hue(accent: Color) -> f32 {
    let [_, a, b, _] = accent.alpha(1.0).to_oklab();
    if a.hypot(b) < GREY {
        GREY_HUE
    } else {
        b.atan2(a)
    }
}

fn reading(hue: f32, surface: Color, light: bool) -> Color {
    let (sin, cos) = hue.sin_cos();
    let (start, end) = if light {
        (START_LIGHT, 0.0)
    } else {
        (START_DARK, 1.0)
    };
    let mut out = shade(start, cos, sin);
    for step in 1..=LIGHTNESS_STEPS {
        if ratio(out, surface) >= NON_TEXT {
            break;
        }
        let t = f32::from(step) / f32::from(LIGHTNESS_STEPS);
        out = shade((end - start).mul_add(t, start), cos, sin);
    }
    out
}

fn shade(l: f32, cos: f32, sin: f32) -> Color {
    let mut chroma = CHROMA;
    loop {
        let c = Color::from_oklab_unclamped([l, chroma * cos, chroma * sin, 1.0]);
        if in_gamut(c) || chroma <= 0.0 {
            return Color {
                r: c.r.clamp(0.0, 1.0),
                g: c.g.clamp(0.0, 1.0),
                b: c.b.clamp(0.0, 1.0),
                a: 1.0,
            };
        }
        chroma = (chroma - CHROMA_STEP).max(0.0);
    }
}

fn in_gamut(c: Color) -> bool {
    [c.r, c.g, c.b].iter().all(|v| (0.0..=1.0).contains(v))
}

fn ratio(a: Color, b: Color) -> f32 {
    let (x, y) = (a.luminance(), b.luminance());
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn linear(r: f32, g: f32, b: f32) -> Color {
        Color { r, g, b, a: 1.0 }
    }

    fn distance(x: Color, y: Color) -> f32 {
        let ([l1, a1, b1, _], [l2, a2, b2, _]) = (x.to_oklab(), y.to_oklab());
        (l1 - l2).hypot(a1 - a2).hypot(b1 - b2)
    }

    fn hue_of(c: Color) -> f32 {
        let [_, a, b, _] = c.to_oklab();
        b.atan2(a)
    }

    const LIGHT: Color = linear(0.95, 0.95, 0.95);
    const DARK: Color = linear(0.01, 0.01, 0.012);

    fn least_distance(colours: &[Color]) -> f32 {
        let mut least = f32::INFINITY;
        for (i, x) in colours.iter().enumerate() {
            for y in &colours[i + 1..] {
                least = least.min(distance(*x, *y));
            }
        }
        least
    }

    fn turned(x: f32, y: f32) -> f32 {
        let d = (x - y).rem_euclid(TAU);
        d.min(TAU - d)
    }

    #[test]
    fn every_series_reads_against_a_light_and_a_dark_panel() {
        let accents = [
            linear(0.9, 0.8, 0.1),
            linear(0.05, 0.05, 0.4),
            linear(0.5, 0.5, 0.5),
        ];
        for accent in accents {
            for surface in [LIGHT, DARK] {
                for colour in palette(surface, accent) {
                    assert!(
                        ratio(colour, surface) >= NON_TEXT,
                        "{colour:?} on {surface:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_series_keeps_its_hue_in_light_and_dark() {
        let accent = linear(0.0, 0.1, 0.6);
        let (light, dark) = (palette(LIGHT, accent), palette(DARK, accent));
        for (i, (x, y)) in light.iter().zip(dark.iter()).enumerate() {
            assert!(
                turned(hue_of(*x), hue_of(*y)) < 0.05,
                "series {i}: {x:?} against {y:?}"
            );
        }
    }

    #[test]
    fn the_first_series_takes_the_accents_hue() {
        let accent = linear(0.6, 0.0, 0.0);
        let series = palette(LIGHT, accent);
        assert!(turned(hue_of(series[0]), hue_of(accent)) < 0.05);
    }

    #[test]
    fn a_grey_accent_still_fills_eight_distinct_colours() {
        let series = palette(Color::WHITE, linear(0.2, 0.2, 0.2));
        assert!(least_distance(&series) >= 0.05, "{series:?}");
    }

    #[test]
    fn a_series_past_the_last_repeats_from_the_first() {
        let colours = ChartColors {
            series: palette(Color::WHITE, linear(0.0, 0.1, 0.6)),
        };
        assert_eq!(colours.at(CHART_SERIES), colours.at(0));
        assert_eq!(colours.at(CHART_SERIES + 3), colours.series[3]);
    }
}
