//! The chart series palette: eight categorical colours per scheme for a
//! chart's bars, lines and slices. The declaration has no chart group, so
//! the palette is derived from roles every theme declares, and each colour
//! theme laid over a brand derives its own: the accent, the four status
//! solids and the syntax colours, in that order, each moved toward black or
//! white until it reads against the panel as a graphic (WCAG 1.4.11), and
//! taken only where it stands apart from the colours already taken. Where
//! the roles give fewer than eight, hues around the accent's fill the rest
//! at its lightness.

use std::f32::consts::TAU;

use rune::Color;
use rune_kit::Kit;

use crate::accent::reaching;
use crate::ext::SyntaxColors;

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
// Why: the least Oklab distance a new colour keeps from those taken, tried
// in turn; 0.1 reads as another category at a glance, and the lower floors
// let a theme with few distinct roles still fill eight.
const DISTINCT: [f32; 4] = [0.1, 0.07, 0.05, 0.0];
// Why: the hue wheel the fill draws from: 24 steps visited 7 at a time, so
// consecutive picks land far apart, at no less than this chroma so a grey
// accent still yields hues.
const HUES: usize = 24;
const HUE_STRIDE: usize = 7;
const MIN_CHROMA: f32 = 0.15;

pub(crate) fn chart_colors(kit: &Kit, syntax: &SyntaxColors) -> ChartColors {
    let c = &kit.c;
    let roles = [
        c.border_active,
        c.success.icon,
        c.warning.icon,
        c.danger.icon,
        c.info.icon,
        syntax.keyword,
        syntax.string,
        syntax.function,
        syntax.type_name,
        syntax.number,
        syntax.constant,
        syntax.tag,
        syntax.attribute,
        syntax.property,
    ];
    ChartColors {
        series: palette(c.bg_base, &roles),
    }
}

// Why: the roles in order, then the accent's hue wheel, each made to read
// on `surface`; the first role is the accent the wheel turns from.
fn palette(surface: Color, roles: &[Color]) -> [Color; CHART_SERIES] {
    let surface = surface.alpha(1.0);
    let anchor = roles.first().copied().unwrap_or(surface);
    let pool: Vec<Color> = roles
        .iter()
        .copied()
        .chain(wheel(anchor))
        .map(|colour| reaching(colour.alpha(1.0), surface, NON_TEXT))
        .collect();
    let mut taken: Vec<Color> = Vec::with_capacity(CHART_SERIES);
    for floor in DISTINCT {
        for colour in &pool {
            if taken.len() == CHART_SERIES {
                break;
            }
            if !taken.contains(colour) && taken.iter().all(|t| distance(*t, *colour) >= floor) {
                taken.push(*colour);
            }
        }
    }
    std::array::from_fn(|i| taken.get(i % taken.len().max(1)).copied().unwrap_or(anchor))
}

fn wheel(anchor: Color) -> impl Iterator<Item = Color> {
    let [l, a, b, _] = anchor.to_oklab();
    let chroma = a.hypot(b).max(MIN_CHROMA);
    let hue = b.atan2(a);
    (1..HUES).map(move |step| {
        let turn = TAU * ((step * HUE_STRIDE) % HUES) as f32 / HUES as f32;
        let (sin, cos) = (hue + turn).sin_cos();
        Color::from_oklab([l, chroma * cos, chroma * sin, 1.0])
    })
}

fn distance(x: Color, y: Color) -> f32 {
    let ([l1, a1, b1, _], [l2, a2, b2, _]) = (x.to_oklab(), y.to_oklab());
    (l1 - l2).hypot(a1 - a2).hypot(b1 - b2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn linear(r: f32, g: f32, b: f32) -> Color {
        Color { r, g, b, a: 1.0 }
    }

    fn ratio(a: Color, b: Color) -> f32 {
        let (x, y) = (a.luminance(), b.luminance());
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    fn least_distance(colours: &[Color]) -> f32 {
        let mut least = f32::INFINITY;
        for (i, x) in colours.iter().enumerate() {
            for y in &colours[i + 1..] {
                least = least.min(distance(*x, *y));
            }
        }
        least
    }

    #[test]
    fn every_series_reads_against_a_light_and_a_dark_panel() {
        let roles = [
            linear(0.9, 0.8, 0.1),
            linear(0.05, 0.05, 0.1),
            linear(0.5, 0.5, 0.5),
        ];
        for surface in [linear(0.95, 0.95, 0.95), linear(0.01, 0.01, 0.012)] {
            for colour in palette(surface, &roles) {
                assert!(
                    ratio(colour, surface) >= NON_TEXT,
                    "{colour:?} on {surface:?}"
                );
            }
        }
    }

    #[test]
    fn one_grey_role_still_fills_eight_distinct_colours() {
        let series = palette(Color::WHITE, &[linear(0.2, 0.2, 0.2)]);
        assert!(least_distance(&series) >= DISTINCT[2], "{series:?}");
    }

    #[test]
    fn distinct_roles_that_read_are_kept_in_order() {
        let roles = [
            linear(0.0, 0.1, 0.6),
            linear(0.6, 0.0, 0.0),
            linear(0.0, 0.3, 0.0),
        ];
        let series = palette(Color::WHITE, &roles);
        assert_eq!(&series[..roles.len()], &roles);
    }

    #[test]
    fn a_role_too_close_to_one_taken_is_passed_over() {
        let blue = linear(0.0, 0.1, 0.6);
        let series = palette(
            Color::WHITE,
            &[blue, linear(0.0, 0.1, 0.62), linear(0.6, 0.0, 0.0)],
        );
        assert_eq!(series[1], linear(0.6, 0.0, 0.0));
    }

    #[test]
    fn a_series_past_the_last_repeats_from_the_first() {
        let colours = ChartColors {
            series: palette(Color::WHITE, &[linear(0.0, 0.1, 0.6)]),
        };
        assert_eq!(colours.at(CHART_SERIES), colours.at(0));
        assert_eq!(colours.at(CHART_SERIES + 3), colours.series[3]);
    }
}
