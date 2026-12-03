//! Where a graph's nodes land in a box: clustered and radial, the same for
//! the same model every time (nodes are taken in id order; nothing is random
//! and nothing is simulated).
//!
//! The clusters stand on a ring about the centre (one cluster takes the
//! centre), each with a disc of the box to itself. A cluster's hub is at its
//! centre and its leaves on orbits around it, as many to an orbit as fit
//! without touching; a crowded cluster draws its leaves smaller until they
//! fit its disc. A bridge lands at the average of the clusters it joins,
//! pulled toward the centre and kept clear of every cluster.

use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::bridges::{joined, place_bridges};
use super::{GraphModel, GraphNode, NodeRole};

// Why: a hub's and a leaf's radius as a share of the box's shorter side.
pub(super) const HUB: f32 = 0.055;
pub(super) const LEAF: f32 = 0.016;
// Why: the clear space around a leaf, as a share of its radius.
pub(super) const GAP: f32 = 0.5;
// Why: the share of its disc a cluster fills, the rest being the room the
// bridges and the neighbouring clusters keep; and the most of it a hub takes.
const FILL: f32 = 0.86;
const HUB_SHARE: f32 = 0.35;
// Why: a weight scales a node's area, held to between half and twice.
const WEIGHT_MIN: f32 = 0.5;
const WEIGHT_MAX: f32 = 2.0;
// Why: orbit counts step, so one shrink can fall short; each pass closes
// most of what is left.
const FIT_PASSES: usize = 6;

/// Each node's centre and radius, by id, in the box's own points.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GraphLayout {
    pub points: BTreeMap<String, [f32; 2]>,
    pub radii: BTreeMap<String, f32>,
}

impl GraphLayout {
    #[must_use]
    pub fn point(&self, id: &str) -> Option<[f32; 2]> {
        self.points.get(id).copied()
    }

    #[must_use]
    pub fn radius(&self, id: &str) -> f32 {
        self.radii.get(id).copied().unwrap_or_default()
    }

    pub(super) fn put(&mut self, id: &str, at: [f32; 2], radius: f32) {
        self.points.insert(id.to_owned(), at);
        self.radii.insert(id.to_owned(), radius);
    }
}

#[derive(Default)]
pub(super) struct Cluster<'a> {
    hub: Option<&'a GraphNode>,
    leaves: Vec<&'a GraphNode>,
    pub(super) at: [f32; 2],
    pub(super) extent: f32,
}

impl Cluster<'_> {
    pub(super) const fn site(at: [f32; 2], extent: f32) -> Self {
        Self {
            hub: None,
            leaves: Vec::new(),
            at,
            extent,
        }
    }
}

pub(super) const fn sane(v: f32) -> f32 {
    if v.is_finite() { v.max(0.0) } else { 0.0 }
}

pub(super) fn scale(node: &GraphNode) -> f32 {
    let weight = if node.weight.is_finite() {
        node.weight
    } else {
        1.0
    };
    weight.clamp(WEIGHT_MIN, WEIGHT_MAX).sqrt()
}

pub(super) fn polar([x, y]: [f32; 2], radius: f32, angle: f32) -> [f32; 2] {
    [
        radius.mul_add(angle.cos(), x),
        radius.mul_add(angle.sin(), y),
    ]
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

// Why: `p` moved straight away from `from` until it is `reach` off; a
// point on top of `from` goes up, there being no way to prefer.
pub(super) fn pushed(p: [f32; 2], from: [f32; 2], reach: f32) -> [f32; 2] {
    let d = distance(p, from);
    if d >= reach {
        p
    } else if d > f32::EPSILON {
        let k = reach / d;
        [
            (p[0] - from[0]).mul_add(k, from[0]),
            (p[1] - from[1]).mul_add(k, from[1]),
        ]
    } else {
        polar(from, reach, -FRAC_PI_2)
    }
}

// Why: the orbits `count` leaves of radius `leaf` take around a hub of
// radius `hub`: each orbit's radius and how many it holds, an orbit
// holding as many as sit on it a gap apart.
fn orbits(hub: f32, leaf: f32, count: usize) -> Vec<(f32, usize)> {
    let gap = leaf * GAP;
    let pitch = leaf.mul_add(2.0, gap);
    let mut out = Vec::new();
    let mut left = count;
    while left > 0 {
        let radius = pitch.mul_add(out.len() as f32, hub + gap + leaf);
        let half = (pitch / 2.0 / radius).min(1.0).asin();
        let fits = if half > 0.0 {
            (PI / half) as usize
        } else {
            left
        };
        let take = fits.clamp(1, left);
        out.push((radius, take));
        left -= take;
    }
    out
}

fn place_cluster(out: &mut GraphLayout, cluster: &mut Cluster<'_>, room: f32, unit: f32) {
    let hub = cluster.hub.map_or(0.0, |node| {
        let radius = (unit * HUB * scale(node)).min(room * HUB_SHARE);
        out.put(&node.id, cluster.at, radius);
        radius
    });
    cluster.extent = hub;
    let widest = cluster
        .leaves
        .iter()
        .map(|n| scale(n))
        .fold(0.0f32, f32::max);
    if cluster.leaves.is_empty() {
        return;
    }
    let extent = |fit: f32| {
        let leaf = unit * LEAF * widest * fit;
        orbits(hub, leaf, cluster.leaves.len())
            .last()
            .map_or(hub, |(radius, _)| radius + leaf)
    };
    let mut fit = 1.0f32;
    for _ in 0..FIT_PASSES {
        let needs = extent(fit);
        if needs <= room || needs <= 0.0 {
            break;
        }
        fit *= room / needs;
    }
    let leaf = unit * LEAF * widest * fit;
    let mut leaves = cluster.leaves.iter();
    for (ring, (radius, take)) in orbits(hub, leaf, cluster.leaves.len())
        .into_iter()
        .enumerate()
    {
        // Why: each orbit starts half a step on from the one inside it,
        // so leaves do not line up as spokes.
        let step = TAU / take as f32;
        let start = (step / 2.0).mul_add(ring as f32, -FRAC_PI_2);
        for (slot, node) in leaves.by_ref().take(take).enumerate() {
            let at = polar(cluster.at, radius, step.mul_add(slot as f32, start));
            out.put(&node.id, at, unit * LEAF * scale(node) * fit);
        }
        cluster.extent = radius + leaf;
    }
}

// Why: a coordinate held `radius` inside `0..=span`; a node wider than the
// box takes the middle.
pub(super) fn inside(v: f32, radius: f32, span: f32) -> f32 {
    if radius * 2.0 >= span {
        span / 2.0
    } else {
        v.clamp(radius, span - radius)
    }
}

#[must_use]
pub fn layout(model: &GraphModel, size: [f32; 2]) -> GraphLayout {
    let (w, h) = (sane(size[0]), sane(size[1]));
    let (unit, centre) = (w.min(h), [w / 2.0, h / 2.0]);
    let mut nodes: Vec<&GraphNode> = model.nodes.iter().collect();
    nodes.sort_by(|a, b| a.id.cmp(&b.id));
    nodes.dedup_by(|a, b| a.id == b.id);

    let mut groups: BTreeMap<usize, Cluster<'_>> = BTreeMap::new();
    let mut bridges = Vec::new();
    for node in nodes {
        match node.role {
            NodeRole::Bridge => bridges.push(node),
            NodeRole::Hub => {
                let cluster = groups.entry(node.group).or_default();
                if cluster.hub.is_none() {
                    cluster.hub = Some(node);
                } else {
                    cluster.leaves.push(node);
                }
            },
            NodeRole::Leaf => groups.entry(node.group).or_default().leaves.push(node),
        }
    }
    let mut clusters: Vec<Cluster<'_>> = groups.into_values().collect();

    // Why: `count` discs of radius `disc` on a ring of radius `ring`, each
    // touching its neighbours and the box: `ring * sin(pi / count) = disc`
    // and `ring + disc` is half the shorter side. The ring is stretched to
    // an ellipse along the longer side, which only moves the discs apart.
    let count = clusters.len();
    let disc = if count > 1 {
        let s = (PI / count as f32).sin();
        unit / 2.0 * s / (1.0 + s)
    } else {
        unit / 2.0
    };
    let reach = if count > 1 {
        [w / 2.0 - disc, h / 2.0 - disc]
    } else {
        [0.0; 2]
    };
    let mut out = GraphLayout::default();
    let mut home = BTreeMap::new();
    for (i, cluster) in clusters.iter_mut().enumerate() {
        let angle = (TAU / count as f32).mul_add(i as f32, -FRAC_PI_2);
        cluster.at = [
            reach[0].mul_add(angle.cos(), centre[0]),
            reach[1].mul_add(angle.sin(), centre[1]),
        ];
        place_cluster(&mut out, cluster, disc * FILL, unit);
        for node in cluster.hub.iter().chain(&cluster.leaves) {
            home.insert(node.id.as_str(), i);
        }
    }
    let sets = joined(model, &home, &bridges);
    place_bridges(&mut out, &sets, &clusters, centre, unit);

    for (id, at) in &mut out.points {
        let radius = out.radii.get(id).copied().unwrap_or_default();
        *at = [inside(at[0], radius, w), inside(at[1], radius, h)];
    }
    out
}
