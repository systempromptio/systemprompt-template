//! Arrow keys over a graph: the neighbour that lies the pressed way.

use std::collections::{BTreeMap, BTreeSet};

use super::{GraphModel, neighbours};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Way {
    Left,
    Right,
    Up,
    Down,
}

impl Way {
    pub(super) const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Up, Self::Down];

    const fn unit(self) -> [f32; 2] {
        match self {
            Self::Left => [-1.0, 0.0],
            Self::Right => [1.0, 0.0],
            Self::Up => [0.0, -1.0],
            Self::Down => [0.0, 1.0],
        }
    }
}

fn toward(
    near: &BTreeSet<String>,
    at: &BTreeMap<&str, ([f32; 2], f32)>,
    from: &str,
    way: Way,
) -> Option<String> {
    let &(origin, _) = at.get(from)?;
    let [ux, uy] = way.unit();
    near.iter()
        .filter_map(|id| {
            let &(p, _) = at.get(id.as_str())?;
            let (dx, dy) = (p[0] - origin[0], p[1] - origin[1]);
            let length = dx.hypot(dy);
            if length <= f32::EPSILON {
                return None;
            }
            let along = dy.mul_add(uy, dx * ux) / length;
            (along > 0.0).then(|| (length * (2.0 - along), id.clone()))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)))
        .map(|(_, id)| id)
}

pub(super) fn targets(
    model: &GraphModel,
    at: &BTreeMap<&str, ([f32; 2], f32)>,
    from: &str,
) -> [Option<String>; 4] {
    let near = neighbours(model, from);
    Way::ALL.map(|h| toward(&near, at, from, h))
}
