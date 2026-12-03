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
    pub plate: bool,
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

fn grown([x, y, w, h]: [f32; 4], by: f32) -> [f32; 4] {
    [x - by, y - by, by.mul_add(2.0, w), by.mul_add(2.0, h)]
}

const fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

fn covers(rect: [f32; 4], disc: &Disc<'_>) -> bool {
    let nx = disc.at[0].clamp(rect[0], rect[0] + rect[2]);
    let ny = disc.at[1].clamp(rect[1], rect[1] + rect[3]);
    (disc.at[0] - nx).hypot(disc.at[1] - ny) < disc.radius
}

pub(super) type Segment = ([f32; 2], [f32; 2]);

pub(super) fn crosses(rect: [f32; 4], (from, to): Segment) -> bool {
    let delta = [to[0] - from[0], to[1] - from[1]];
    let mut enter = 0.0f32;
    let mut leave = 1.0f32;
    for axis in 0..2 {
        let (low, high) = (rect[axis], rect[axis] + rect[axis + 2]);
        if delta[axis].abs() <= f32::EPSILON {
            if from[axis] <= low || from[axis] >= high {
                return false;
            }
            continue;
        }
        let a = (low - from[axis]) / delta[axis];
        let b = (high - from[axis]) / delta[axis];
        enter = enter.max(a.min(b));
        leave = leave.min(a.max(b));
        if enter >= leave {
            return false;
        }
    }
    true
}

fn crossings(rect: [f32; 4], segments: &[Segment]) -> usize {
    segments.iter().filter(|s| crosses(rect, **s)).count()
}

fn clamp(v: f32, size: f32, span: f32) -> f32 {
    if size >= span {
        0.0
    } else {
        v.clamp(0.0, span - size)
    }
}

const STEPS: [f32; 3] = [0.0, 0.5, 1.0];

fn candidates(ask: &Ask, label: [f32; 2], m: &Metrics, bounds: [f32; 2]) -> Vec<[f32; 4]> {
    let [wide, tall] = label;
    let [across, down] = ask.at;
    let reach = ask.radius + m.gap;
    let mut spots = Vec::with_capacity(STEPS.len() * 8);
    for step in STEPS {
        let more = step * tall;
        spots.extend([
            [across - wide / 2.0, down + reach + more],
            [across - wide / 2.0, down - reach - tall - more],
            [across + reach, down - tall / 2.0 + more],
            [across - reach - wide, down - tall / 2.0 + more],
            [across + reach, down - tall / 2.0 - more],
            [across - reach - wide, down - tall / 2.0 - more],
            [across + reach / 2.0, down + reach + more],
            [across - wide - reach / 2.0, down + reach + more],
        ]);
    }
    spots
        .into_iter()
        .map(|[left, top]| {
            [
                clamp(left, wide, bounds[0]),
                clamp(top, tall, bounds[1]),
                wide.min(bounds[0]),
                tall,
            ]
        })
        .collect()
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
        let size = [
            m.gap.mul_add(2.0, text.chars().count() as f32 * m.glyph),
            m.line,
        ];
        let options = candidates(&ask, size, m, bounds);
        let clear_of_labels =
            |r: &[f32; 4]| placed.iter().all(|s| !overlaps(grown(*r, m.gap), s.rect));
        let clear_of_discs = |r: &[f32; 4]| discs.iter().all(|d| d.id == ask.id || !covers(*r, d));
        let clear_of_edges = |r: &[f32; 4]| {
            ask.rank == Rank::Edge
                || ask.rank == Rank::Link
                || segments.iter().all(|s| !crosses(*r, *s))
        };
        let least_crossed = |pool: Vec<&[f32; 4]>| {
            pool.into_iter()
                .min_by_key(|r| crossings(**r, segments))
                .map(|r| {
                    (
                        *r,
                        ask.rank != Rank::Edge
                            && ask.rank != Rank::Link
                            && crossings(*r, segments) > 0,
                    )
                })
        };
        let chosen = options
            .iter()
            .find(|r| clear_of_labels(r) && clear_of_discs(r) && clear_of_edges(r))
            .map(|r| (*r, false))
            .or_else(|| {
                least_crossed(
                    options
                        .iter()
                        .filter(|r| clear_of_labels(r) && clear_of_discs(r))
                        .collect(),
                )
            })
            .or_else(|| {
                (ask.rank <= Rank::Bridge && ask.rank != Rank::Link)
                    .then(|| least_crossed(options.iter().filter(|r| clear_of_labels(r)).collect()))
                    .flatten()
            })
            .or_else(|| {
                (ask.rank <= Rank::Hub && ask.rank != Rank::Link)
                    .then(|| options.first().map(|r| (*r, true)))
                    .flatten()
            });
        if let Some((rect, plate)) = chosen {
            placed.push(Spot {
                id: ask.id,
                text,
                rect,
                rank: ask.rank,
                plate,
            });
        }
    }
    placed
}
