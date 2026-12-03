//! The clustered layout: each group packed as a sunflower about its hub and
//! the clusters shelved across the box, the same for the same model every
//! time.

use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;

use super::bridges::{joined, place_bridges};
use super::layout::{Cluster, GAP, GraphLayout, HUB, LEAF, inside, layout, polar, sane, scale};
use super::{GraphModel, GraphNode, LayoutKind, NodeRole};

const GOLDEN_ANGLE: f32 = 2.399_963_2;
const SPREAD: f32 = 0.8;
const FILL: f32 = 0.84;
const SEARCH_PASSES: usize = 24;
const GROW_MOST: f32 = 1.0;

#[must_use]
pub fn layout_with(kind: LayoutKind, model: &GraphModel, size: [f32; 2]) -> GraphLayout {
    match kind {
        LayoutKind::Radial => layout(model, size),
        LayoutKind::Clustered => clustered(model, size),
    }
}

struct Pack<'a> {
    hub: Option<&'a GraphNode>,
    leaves: Vec<&'a GraphNode>,
}

struct Sizes {
    hub: f32,
    leaf: f32,
    first: f32,
    step: f32,
}

impl Pack<'_> {
    fn sizes(&self, unit: f32) -> Sizes {
        let hub = self.hub.map_or(0.0, |h| unit * HUB * scale(h));
        let widest = self.leaves.iter().map(|n| scale(n)).fold(0.0f32, f32::max);
        let leaf = unit * LEAF * widest;
        let gap = leaf * GAP;
        let first = if self.hub.is_some() {
            hub + gap + leaf
        } else {
            0.0
        };
        let step = leaf.mul_add(2.0, gap) * SPREAD;
        Sizes {
            hub,
            leaf,
            first,
            step,
        }
    }

    fn extent(&self, unit: f32) -> f32 {
        let s = self.sizes(unit);
        if self.leaves.is_empty() {
            return s.hub;
        }
        let count = self.leaves.len() as f32;
        s.first.mul_add(s.first, count * s.step * s.step).sqrt() + s.leaf
    }

    fn place(&self, out: &mut GraphLayout, at: [f32; 2], unit: f32) {
        let s = self.sizes(unit);
        if let Some(hub) = self.hub {
            out.put(&hub.id, at, s.hub);
        }
        for (k, node) in self.leaves.iter().enumerate() {
            let radius = s.first.mul_add(s.first, k as f32 * s.step * s.step).sqrt();
            let angle = GOLDEN_ANGLE.mul_add(k as f32, -FRAC_PI_2);
            out.put(
                &node.id,
                polar(at, radius, angle),
                unit * LEAF * scale(node),
            );
        }
    }
}

fn shelves(extents: &[f32], scale: f32, width: f32, gap: f32) -> (Vec<Vec<usize>>, f32) {
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut used = 0.0f32;
    for (i, e) in extents.iter().enumerate() {
        let d = e * scale * 2.0;
        match rows.last_mut() {
            Some(row) if used + gap + d <= width => {
                row.push(i);
                used += gap + d;
            },
            _ => {
                rows.push(vec![i]);
                used = d;
            },
        }
    }
    let tallest: f32 = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|i| extents[*i] * scale * 2.0)
                .fold(0.0f32, f32::max)
        })
        .sum();
    let height = gap.mul_add(rows.len().saturating_sub(1) as f32, tallest);
    (rows, height)
}

fn fits(extents: &[f32], scale: f32, [w, h]: [f32; 2], gap: f32) -> bool {
    let widest = extents.iter().fold(0.0f32, |m, e| m.max(e * scale * 2.0));
    widest <= w && shelves(extents, scale, w, gap * scale).1 <= h * FILL
}

fn grouped(model: &GraphModel) -> (Vec<Pack<'_>>, Vec<&GraphNode>) {
    let mut nodes: Vec<&GraphNode> = model.nodes.iter().collect();
    nodes.sort_by(|a, b| a.id.cmp(&b.id));
    nodes.dedup_by(|a, b| a.id == b.id);
    let mut groups: BTreeMap<usize, Pack<'_>> = BTreeMap::new();
    let mut bridges = Vec::new();
    for node in nodes {
        if node.role == NodeRole::Bridge {
            bridges.push(node);
            continue;
        }
        let pack = groups.entry(node.group).or_insert_with(|| Pack {
            hub: None,
            leaves: Vec::new(),
        });
        if node.role == NodeRole::Hub && pack.hub.is_none() {
            pack.hub = Some(node);
        } else {
            pack.leaves.push(node);
        }
    }
    for pack in groups.values_mut() {
        pack.leaves
            .sort_by(|a, b| scale(b).total_cmp(&scale(a)).then_with(|| a.id.cmp(&b.id)));
    }
    (groups.into_values().collect(), bridges)
}

fn growth(extents: &[f32], bounds: [f32; 2], gap: f32) -> f32 {
    let (mut least, mut most) = (0.0f32, GROW_MOST);
    if fits(extents, most, bounds, gap) {
        return most;
    }
    for _ in 0..SEARCH_PASSES {
        let mid = f32::midpoint(least, most);
        if fits(extents, mid, bounds, gap) {
            least = mid;
        } else {
            most = mid;
        }
    }
    least
}

#[must_use]
pub fn clustered(model: &GraphModel, size: [f32; 2]) -> GraphLayout {
    let (wide, high) = (sane(size[0]), sane(size[1]));
    let unit = wide.min(high);
    let (packs, bridges) = grouped(model);
    let extents: Vec<f32> = packs.iter().map(|p| p.extent(unit)).collect();
    let gap = unit * HUB;
    let grow = growth(&extents, [wide, high], gap);
    let step = gap * grow;
    let (rows, used) = shelves(&extents, grow, wide, step);
    let mut out = GraphLayout::default();
    let mut sites = Vec::with_capacity(packs.len());
    let mut home = BTreeMap::new();
    let slack = (high - used).max(0.0) / (rows.len() + 1) as f32;
    let mut top = slack;
    for row in &rows {
        let tall = row
            .iter()
            .map(|i| extents[*i] * grow * 2.0)
            .fold(0.0f32, f32::max);
        let span: f32 = row.iter().map(|i| extents[*i] * grow * 2.0).sum();
        let span = step.mul_add(row.len().saturating_sub(1) as f32, span);
        let mut left = (wide - span).max(0.0) / 2.0;
        for i in row {
            let radius = extents[*i] * grow;
            let at = [left + radius, top + tall / 2.0];
            packs[*i].place(&mut out, at, unit * grow);
            for node in packs[*i].hub.iter().chain(&packs[*i].leaves) {
                home.insert(node.id.as_str(), sites.len());
            }
            sites.push(Cluster::site(at, radius));
            left += radius.mul_add(2.0, step);
        }
        top += step + tall + slack;
    }
    let sets = joined(model, &home, &bridges);
    place_bridges(
        &mut out,
        &sets,
        &sites,
        [wide / 2.0, high / 2.0],
        unit * grow,
    );
    for (id, at) in &mut out.points {
        let radius = out.radii.get(id).copied().unwrap_or_default();
        *at = [inside(at[0], radius, wide), inside(at[1], radius, high)];
    }
    out
}
