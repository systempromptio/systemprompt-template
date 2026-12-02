//! Bars and lines on a value axis: gridlines at the ticks, one group of bars
//! or one point per category, laid across the canvas's width as laid out,
//! so the plot follows the pane. Tick and category labels are text beside
//! and under the canvas, spaced to match.

use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{Color, El, LineCap, Shape, canvas_with, col, row, text};
use crate::typography::TextRole;

use super::ticks::Ticks;

// Why: the share of a category's width left as space around its bars.
const GROUP_GAP: f32 = 0.3;
// Why: a line is drawn twice the icon stroke, and a lone point as a dot
// twice that across, so one value still shows.
const LINE_WEIGHT: f32 = 2.0;
const DOT: f32 = 2.0;

/// What a bar or line plot draws, in the caller's colours.
#[derive(Debug, Clone, PartialEq)]
pub struct Plot {
    pub bars: bool,
    pub categories: Vec<String>,
    pub values: Vec<Vec<Option<f64>>>,
    pub colors: Vec<Color>,
    pub ticks: Ticks,
    pub grid: Color,
    pub hairline: f32,
    pub stroke: f32,
}

impl Plot {
    #[must_use]
    pub fn shape(&self, [width, height]: [f32; 2]) -> Shape {
        let y = |v: f64| (self.ticks.share(v) as f32).mul_add(-height, height);
        let mut shape = Shape::new();
        for tick in self.ticks.values() {
            let at = y(tick);
            shape = shape.line(
                [0.0, at],
                [width, at],
                self.hairline,
                LineCap::Butt,
                self.grid,
            );
        }
        let n = self.categories.len().max(1) as f32;
        let group = width / n;
        if self.bars {
            let series = self.values.len().max(1) as f32;
            let bar = group * (1.0 - GROUP_GAP) / series;
            let zero = y(0.0);
            for (s, values) in self.values.iter().enumerate() {
                for (i, value) in values.iter().enumerate() {
                    let Some(v) = value.filter(|v| v.is_finite()) else {
                        continue;
                    };
                    let x = bar.mul_add(s as f32, group.mul_add(i as f32, group * GROUP_GAP / 2.0));
                    let (top, bottom) = (y(v).min(zero), y(v).max(zero));
                    shape = shape.rect([x, top, bar, bottom - top], self.colors[s]);
                }
            }
            return shape;
        }
        for (s, values) in self.values.iter().enumerate() {
            let points: Vec<[f32; 2]> = values
                .iter()
                .enumerate()
                .filter_map(|(i, v)| {
                    v.filter(|v| v.is_finite())
                        .map(|v| [group * (i as f32 + 0.5), y(v)])
                })
                .collect();
            let color = self.colors[s];
            if let [only] = points.as_slice() {
                let r = self.stroke * DOT;
                shape = shape.rounded_rect([only[0] - r, only[1] - r, r * 2.0, r * 2.0], r, color);
            } else {
                shape = shape.stroke(points, self.stroke * LINE_WEIGHT, color);
            }
        }
        shape
    }
}

// Why: the plot with its value labels down the leading side, from the top
// tick to the bottom one, and the category labels under it, one equal
// share of the width each, as the bars and points are spaced.
pub(super) fn view(t: &Tokens, key: &str, plot: Plot, summary: String, height: f32) -> El {
    let s = &t.layout.space;
    let meta = TextRole::Meta.style(t, SizeClass::Regular);
    let ink = TextRole::Meta.ink(t);
    let ticks = plot.ticks.values();
    let axis = col()
        .key(format!("{key}-y-ticks"))
        .h(height)
        .justify_between()
        .items_end()
        .a11y_hidden()
        .children(ticks.iter().rev().map(|v| {
            text(crate::table::figure(*v))
                .font(crate::table::tabular(meta))
                .color(ink)
        }));
    let share = 1.0 / plot.categories.len().max(1) as f32;
    let labels = row()
        .key(format!("{key}-x-ticks"))
        .w_full()
        .a11y_hidden()
        .children(plot.categories.iter().map(|c| {
            col()
                .w_frac(share)
                .items_center()
                .child(text(c.clone()).font(meta).color(ink).truncate())
        }));
    let canvas = canvas_with(move |size, _| plot.shape(size))
        .key(format!("{key}-plot"))
        .label(summary)
        .w_full()
        .h(height);
    row()
        .key(format!("{key}-axes"))
        .w_full()
        .gap(s.xs)
        .child(axis)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .gap(s.xxs)
                .child(canvas)
                .child(labels),
        )
}
