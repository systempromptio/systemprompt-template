//! A chart of an artifact's series, drawn with Rune's own shapes: bars and
//! lines over a value axis with round-number ticks and gridlines, or a pie.
//! The plot is laid out at the pane's width and redrawn from its laid-out
//! size, so it follows the pane. Series take the theme's series colours in
//! order; more than one series, or a pie's slices, get a legend. The plot is
//! one image to a reader, labelled with a text summary that lists every
//! value. A chart with no values says so in one line; a lone point draws as
//! a dot or a single bar.

mod pie;
mod plot;
mod ticks;

pub use pie::{angles as pie_angles, wedge};
pub use plot::Plot;
pub use ticks::{Ticks, nice};

use crate::empty_state::EmptyState;
use crate::feedback::Tone;
use crate::size_class::SizeClass;
use crate::table::figure;
use crate::theme::Tokens;
use crate::theme::rune::{Color, El, col, el, row, text};
use crate::typography::TextRole;

// Why: the plot's height in points; the width is the pane's.
const PLOT_HEIGHT: f32 = 220.0;
// Why: about this many steps on the value axis.
const TICK_TARGET: usize = 5;

/// Which chart draws the series.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChartKind {
    Bar,
    Line,
    Pie,
}

/// One labelled value of a series.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartPoint {
    pub label: String,
    pub value: f64,
}

/// A named series of points. A pie draws the first series only.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartSeries {
    pub name: String,
    pub points: Vec<ChartPoint>,
}

/// A read-only chart.
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    key: String,
    label: String,
    kind: ChartKind,
    series: Vec<ChartSeries>,
    x_label: Option<String>,
    y_label: Option<String>,
    empty: String,
}

// Why: the series colours, in order, from the theme's status tones until the
// theme declares chart colours of its own; one function, so that swap is
// one edit.
#[must_use]
pub fn series_color(t: &Tokens, i: usize) -> Color {
    const ORDER: [Tone; 5] = [Tone::Accent, Tone::Success, Tone::Warning, Tone::Danger, Tone::Info];
    ORDER[i % ORDER.len()].colors(t).solid
}

impl Chart {
    pub fn new(key: impl Into<String>, label: impl Into<String>, kind: ChartKind) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind,
            series: Vec::new(),
            x_label: None,
            y_label: None,
            empty: String::new(),
        }
    }

    #[must_use]
    pub fn series(mut self, series: Vec<ChartSeries>) -> Self {
        self.series = series;
        self
    }

    #[must_use]
    pub fn x_label(mut self, label: Option<String>) -> Self {
        self.x_label = label;
        self
    }

    #[must_use]
    pub fn y_label(mut self, label: Option<String>) -> Self {
        self.y_label = label;
        self
    }

    #[must_use]
    pub fn empty(mut self, line: impl Into<String>) -> Self {
        self.empty = line.into();
        self
    }

    fn finite(&self) -> impl Iterator<Item = f64> + '_ {
        self.series
            .iter()
            .flat_map(|s| s.points.iter().map(|p| p.value))
            .filter(|v| v.is_finite())
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        match self.kind {
            ChartKind::Pie => self
                .series
                .first()
                .is_none_or(|s| !s.points.iter().any(|p| p.value.is_finite() && p.value > 0.0)),
            ChartKind::Bar | ChartKind::Line => self.finite().next().is_none(),
        }
    }

    // Why: what a reader hears for the plot: the chart's label, then each
    // series by name with every point's label and value.
    #[must_use]
    pub fn summary(&self) -> String {
        let shown = if self.kind == ChartKind::Pie { 1 } else { self.series.len() };
        let parts: Vec<String> = self
            .series
            .iter()
            .take(shown)
            .map(|s| {
                let points: Vec<String> = s
                    .points
                    .iter()
                    .filter(|p| p.value.is_finite())
                    .map(|p| format!("{} {}", p.label, figure(p.value)))
                    .collect();
                format!("{}: {}", s.name, points.join(", "))
            })
            .collect();
        format!("{}. {}", self.label, parts.join("; "))
    }

    fn categories(&self) -> Vec<String> {
        let mut seen: Vec<String> = Vec::new();
        for point in self.series.iter().flat_map(|s| s.points.iter()) {
            if !seen.contains(&point.label) {
                seen.push(point.label.clone());
            }
        }
        seen
    }

    fn plot(&self, t: &Tokens) -> Plot {
        let categories = self.categories();
        let values = self
            .series
            .iter()
            .map(|s| {
                categories
                    .iter()
                    .map(|c| s.points.iter().find(|p| &p.label == c).map(|p| p.value))
                    .collect()
            })
            .collect();
        let low = self.finite().fold(f64::INFINITY, f64::min);
        let high = self.finite().fold(f64::NEG_INFINITY, f64::max);
        Plot {
            bars: self.kind == ChartKind::Bar,
            categories,
            values,
            colors: (0..self.series.len()).map(|i| series_color(t, i)).collect(),
            ticks: nice(low, high, TICK_TARGET),
            grid: t.kit.c.border_muted,
            hairline: t.layout.hairline,
            stroke: t.icons.stroke,
        }
    }

    // Why: the legend's entries: each series for bars and lines with more
    // than one, each slice for a pie.
    fn legend(&self, t: &Tokens) -> Vec<(String, Color)> {
        match self.kind {
            ChartKind::Pie => self.series.first().map_or_else(Vec::new, |s| {
                s.points
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (p.label.clone(), series_color(t, i)))
                    .collect()
            }),
            _ if self.series.len() > 1 => self
                .series
                .iter()
                .enumerate()
                .map(|(i, s)| (s.name.clone(), series_color(t, i)))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn build(self, t: &Tokens) -> El {
        let s = &t.layout.space;
        let mut root = col()
            .key(self.key.clone())
            .role("figure")
            .label(self.label.clone())
            .w_full()
            .gap(s.sm);
        if self.is_empty() {
            return root.child(EmptyState::new(format!("{}-empty", self.key), self.empty).build(t));
        }
        if let Some(y) = &self.y_label {
            root = root.child(axis_title(t, format!("{}-y-label", self.key), y));
        }
        let summary = self.summary();
        let body = match self.kind {
            ChartKind::Pie => {
                let values: Vec<f64> = self
                    .series
                    .first()
                    .map(|s| s.points.iter().map(|p| p.value).collect())
                    .unwrap_or_default();
                let colors = (0..values.len()).map(|i| series_color(t, i)).collect();
                pie::view(&self.key, (values, colors), summary, PLOT_HEIGHT)
            },
            ChartKind::Bar | ChartKind::Line => {
                plot::view(t, &self.key, self.plot(t), summary, PLOT_HEIGHT)
            },
        };
        root = root.child(body);
        if let Some(x) = &self.x_label {
            root = root.child(axis_title(t, format!("{}-x-label", self.key), x));
        }
        let entries = self.legend(t);
        if !entries.is_empty() {
            root = root.child(legend(t, &self.key, entries));
        }
        root
    }
}

fn axis_title(t: &Tokens, key: String, words: &str) -> El {
    text(words.to_owned())
        .key(key)
        .font(TextRole::Meta.style(t, SizeClass::Regular))
        .color(TextRole::Meta.ink(t))
        .a11y_hidden()
}

fn legend(t: &Tokens, key: &str, entries: Vec<(String, Color)>) -> El {
    let s = &t.layout.space;
    let swatch = t.icons.sm / 2.0;
    col()
        .key(format!("{key}-legend"))
        .a11y_hidden()
        .gap(s.xxs)
        .children(entries.into_iter().enumerate().map(|(i, (name, color))| {
            row()
                .key(format!("{key}-legend-{i}"))
                .gap(s.xs)
                .center_y()
                .child(el().size(swatch, swatch).radius(t.layout.radius_full).fill(color))
                .child(
                    text(name)
                        .font(TextRole::Meta.style(t, SizeClass::Regular))
                        .color(TextRole::Body.ink(t)),
                )
        }))
}
