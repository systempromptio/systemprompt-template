//! The laid-out graph framed in its box: scaled about its centre so the
//! nodes and the names under them fill the box with a margin.

use super::GraphLayout;

const LEAST: f32 = 0.5;
const MOST: f32 = 1.8;

#[must_use]
pub(super) fn framed(mut placed: GraphLayout, [wide, high]: [f32; 2], (pad, below): (f32, f32)) -> GraphLayout {
    if placed.points.is_empty() {
        return placed;
    }
    let mut low = [f32::INFINITY; 2];
    let mut top = [f32::NEG_INFINITY; 2];
    for (id, at) in &placed.points {
        let reach = placed.radii.get(id).copied().unwrap_or_default();
        low = [low[0].min(at[0] - reach), low[1].min(at[1] - reach)];
        top = [top[0].max(at[0] + reach), top[1].max(at[1] + reach + below)];
    }
    let span = [(top[0] - low[0]).max(f32::EPSILON), (top[1] - low[1]).max(f32::EPSILON)];
    let room = [pad.mul_add(-2.0, wide).max(f32::EPSILON), pad.mul_add(-2.0, high).max(f32::EPSILON)];
    let scale = (room[0] / span[0]).min(room[1] / span[1]).clamp(LEAST, MOST);
    let middle = [f32::midpoint(low[0], top[0]), f32::midpoint(low[1], top[1])];
    for at in placed.points.values_mut() {
        *at = [
            (at[0] - middle[0]).mul_add(scale, wide / 2.0),
            (at[1] - middle[1]).mul_add(scale, high / 2.0),
        ];
    }
    placed
}
