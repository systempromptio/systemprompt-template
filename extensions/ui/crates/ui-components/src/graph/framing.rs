//! The laid-out graph framed in its box: each axis scaled about the centre
//! so the nodes and the names under them fill the box with a margin, the two
//! scales kept within a bound of each other so the shape still reads.

use super::GraphLayout;

const LEAST: f32 = 0.5;
const MOST: f32 = 4.0;
const STRETCH: f32 = 4.0;

fn scale_for(room: f32, span: f32) -> Option<f32> {
    (span > f32::EPSILON).then(|| (room / span).clamp(LEAST, MOST))
}

#[must_use]
pub(super) fn framed(
    mut placed: GraphLayout,
    [wide, high]: [f32; 2],
    (pad, below): (f32, f32),
) -> GraphLayout {
    if placed.points.is_empty() {
        return placed;
    }
    let mut low = [f32::INFINITY; 2];
    let mut top = [f32::NEG_INFINITY; 2];
    let mut reach = 0.0f32;
    for (id, at) in &placed.points {
        reach = reach.max(placed.radii.get(id).copied().unwrap_or_default());
        low = [low[0].min(at[0]), low[1].min(at[1])];
        top = [top[0].max(at[0]), top[1].max(at[1])];
    }
    let room = [
        reach
            .mul_add(-2.0, pad.mul_add(-2.0, wide))
            .max(f32::EPSILON),
        (reach.mul_add(-2.0, pad.mul_add(-2.0, high)) - below).max(f32::EPSILON),
    ];
    let across = scale_for(room[0], top[0] - low[0]);
    let down = scale_for(room[1], top[1] - low[1]);
    let (sx, sy) = match (across, down) {
        (Some(x), Some(y)) => (x.min(y * STRETCH), y.min(x * STRETCH)),
        (Some(x), None) => (x, x),
        (None, Some(y)) => (y, y),
        (None, None) => (1.0, 1.0),
    };
    let middle = [f32::midpoint(low[0], top[0]), f32::midpoint(low[1], top[1])];
    for at in placed.points.values_mut() {
        *at = [
            (at[0] - middle[0]).mul_add(sx, wide / 2.0),
            (at[1] - middle[1]).mul_add(sy, (high - below) / 2.0),
        ];
    }
    placed
}
