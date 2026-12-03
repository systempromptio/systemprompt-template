//! Where names go: beside their node, greedily by priority, never over one
//! another and never past the box.

use std::cmp::Ordering;

const ELLIPSIS: char = '\u{2026}';

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Rank {
    Selected,
    Hovered,
    Link,
    Matched,
    Hub,
    Bridge,
    Leaf,
    Edge,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Ask {
    pub id: String,
    pub text: String,
    pub at: [f32; 2],
    pub radius: f32,
    pub rank: Rank,
    pub weight: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Spot {
    pub id: String,
    pub text: String,
    pub rect: [f32; 4],
    pub rank: Rank,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Metrics {
    pub glyph: f32,
    pub line: f32,
    pub gap: f32,
    pub budget: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Disc<'a> {
    pub id: &'a str,
    pub at: [f32; 2],
    pub radius: f32,
}

#[must_use]
pub(super) fn ellipsis(text: &str, budget: usize) -> String {
    let budget = budget.max(1);
    if text.chars().count() <= budget {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(budget - 1).collect();
    out = out.trim_end().to_owned();
    out.push(ELLIPSIS);
    out
}

const fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

fn covers(rect: [f32; 4], disc: &Disc<'_>) -> bool {
    let nx = disc.at[0].clamp(rect[0], rect[0] + rect[2]);
    let ny = disc.at[1].clamp(rect[1], rect[1] + rect[3]);
    (disc.at[0] - nx).hypot(disc.at[1] - ny) < disc.radius
}

const SAMPLES: usize = 12;

pub(super) type Segment = ([f32; 2], [f32; 2]);

fn crosses(rect: [f32; 4], (from, to): Segment) -> bool {
    (0..=SAMPLES).any(|step| {
        let share = step as f32 / SAMPLES as f32;
        let across = (to[0] - from[0]).mul_add(share, from[0]);
        let down = (to[1] - from[1]).mul_add(share, from[1]);
        across > rect[0] && across < rect[0] + rect[2] && down > rect[1] && down < rect[1] + rect[3]
    })
}

fn clamp(v: f32, size: f32, span: f32) -> f32 {
    if size >= span {
        0.0
    } else {
        v.clamp(0.0, span - size)
    }
}

fn candidates(ask: &Ask, label: [f32; 2], m: &Metrics, bounds: [f32; 2]) -> [[f32; 4]; 4] {
    let [wide, tall] = label;
    let [across, down] = ask.at;
    let reach = ask.radius + m.gap;
    let spots = [
        [across - wide / 2.0, down + reach],
        [across + reach, down - tall / 2.0],
        [across - reach - wide, down - tall / 2.0],
        [across - wide / 2.0, down - reach - tall],
    ];
    spots.map(|[left, top]| {
        [
            clamp(left, wide, bounds[0]),
            clamp(top, tall, bounds[1]),
            wide.min(bounds[0]),
            tall,
        ]
    })
}

fn order(a: &Ask, b: &Ask) -> Ordering {
    a.rank
        .cmp(&b.rank)
        .then_with(|| b.weight.total_cmp(&a.weight))
        .then_with(|| a.id.cmp(&b.id))
}

#[must_use]
pub(super) fn place(
    mut asks: Vec<Ask>,
    (discs, segments): (&[Disc<'_>], &[Segment]),
    m: &Metrics,
    bounds: [f32; 2],
) -> Vec<Spot> {
    asks.sort_by(order);
    let mut placed: Vec<Spot> = Vec::with_capacity(asks.len());
    for ask in asks {
        let text = ellipsis(&ask.text, m.budget);
        if matches!(ask.rank, Rank::Link | Rank::Edge) && text != ask.text {
            continue;
        }
        let size = [m.gap.mul_add(2.0, text.chars().count() as f32 * m.glyph), m.line];
        let options = candidates(&ask, size, m, bounds);
        let clear_of_labels = |r: &[f32; 4]| placed.iter().all(|s| !overlaps(*r, s.rect));
        let clear_of_discs = |r: &[f32; 4]| discs.iter().all(|d| d.id == ask.id || !covers(*r, d));
        let clear_of_edges = |r: &[f32; 4]| {
            ask.rank == Rank::Edge
                || ask.rank == Rank::Link
                || segments.iter().all(|s| !crosses(*r, *s))
        };
        let chosen = options
            .iter()
            .find(|r| clear_of_labels(r) && clear_of_discs(r) && clear_of_edges(r))
            .or_else(|| options.iter().find(|r| clear_of_labels(r) && clear_of_discs(r)))
            .or_else(|| {
                (ask.rank <= Rank::Bridge)
                    .then(|| options.iter().find(|r| clear_of_labels(r)))
                    .flatten()
            })
            .copied();
        if let Some(rect) = chosen {
            placed.push(Spot {
                id: ask.id,
                text,
                rect,
                rank: ask.rank,
            });
        }
    }
    placed
}
