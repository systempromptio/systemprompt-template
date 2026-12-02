//! Where a graph's bridges land: each at the average of the clusters it
//! joins, pulled toward the centre, then moved clear of every cluster and
//! of the bridges placed before it.

use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::layout::{Cluster, GAP, GraphLayout, polar, pushed, scale};
use super::{GraphModel, GraphNode};

// Why: a bridge's radius as a share of the box's shorter side, between a
// hub's and a leaf's.
const BRIDGE: f32 = 0.035;
// Why: how far a bridge is drawn from the average of its clusters toward
// the centre.
const PULL: f32 = 0.5;

// Why: the clusters each bridge joins, by the cluster's place on the ring:
// the cluster of every hub or leaf an edge ties it to.
pub(super) fn joined<'a>(
    model: &'a GraphModel,
    home: &BTreeMap<&str, usize>,
    bridges: &[&'a GraphNode],
) -> BTreeMap<Vec<usize>, Vec<&'a GraphNode>> {
    let mut sets: BTreeMap<Vec<usize>, Vec<&GraphNode>> = BTreeMap::new();
    for bridge in bridges {
        let ends: BTreeSet<usize> = model
            .edges
            .iter()
            .filter_map(|e| {
                if e.from == bridge.id {
                    home.get(e.to.as_str())
                } else if e.to == bridge.id {
                    home.get(e.from.as_str())
                } else {
                    None
                }
            })
            .copied()
            .collect();
        sets.entry(ends.into_iter().collect())
            .or_default()
            .push(bridge);
    }
    sets
}

pub(super) fn place_bridges(
    out: &mut GraphLayout,
    sets: &BTreeMap<Vec<usize>, Vec<&GraphNode>>,
    clusters: &[Cluster<'_>],
    centre: [f32; 2],
    unit: f32,
) {
    let mut placed: Vec<([f32; 2], f32)> = Vec::new();
    for (ends, members) in sets {
        let n = ends.len().max(1) as f32;
        let mean = ends.iter().fold([0.0f32; 2], |sum, i| {
            [
                sum[0] + clusters[*i].at[0] / n,
                sum[1] + clusters[*i].at[1] / n,
            ]
        });
        let target = if ends.is_empty() {
            centre
        } else {
            [
                (centre[0] - mean[0]).mul_add(PULL, mean[0]),
                (centre[1] - mean[1]).mul_add(PULL, mean[1]),
            ]
        };
        // Why: bridges joining the same clusters share a target, so they
        // stand on a small ring about it, wide enough to keep them apart.
        let widest = members.iter().map(|m| scale(m)).fold(0.0f32, f32::max) * unit * BRIDGE;
        let spread = if members.len() > 1 {
            widest * (1.0 + GAP) / (PI / members.len() as f32).sin()
        } else {
            0.0
        };
        for (slot, node) in members.iter().enumerate() {
            let radius = unit * BRIDGE * scale(node);
            let gap = radius * GAP;
            let angle = (TAU / members.len() as f32).mul_add(slot as f32, -FRAC_PI_2);
            let mut at = polar(target, spread, angle);
            for cluster in clusters {
                at = pushed(at, cluster.at, cluster.extent + radius + gap);
            }
            for (other, size) in &placed {
                at = pushed(at, *other, size + radius + gap);
            }
            placed.push((at, radius));
            out.put(&node.id, at, radius);
        }
    }
}
