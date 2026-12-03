//! The names drawn over the graph: which nodes and edges ask for one and how
//! each placed name is drawn.

use super::draw::Scene;
use super::labels::{Ask, Disc, Metrics, Rank, place};
use super::{GraphModel, GraphState, GraphView, NodeRole};
use crate::theme::Tokens;
use crate::theme::rune::{El, el};
use crate::typography::{TextRole, caption};

const NAME_SPAN: f32 = 3.0;
const GLYPH_SHARE: f32 = 0.62;
const LINE_SHARE: f32 = 1.4;
const LEAST_BUDGET: usize = 24;
const FEW_NODES: usize = 30;
const LEAF_NAMES_ZOOM: f32 = 1.6;
const EDGE_NAMES_ZOOM: f32 = 2.0;
const EDGE: &str = "edge:";
const BETWEEN: char = '~';

fn inside([x, y]: [f32; 2], [wide, high]: [f32; 2]) -> bool {
    (0.0..=wide).contains(&x) && (0.0..=high).contains(&y)
}

fn rank(id: &str, role: NodeRole, scene: &Scene<'_>, state: &GraphState) -> Rank {
    if scene.selected == Some(id) {
        Rank::Selected
    } else if state.hovered.as_deref() == Some(id) {
        Rank::Hovered
    } else if scene.searching() && scene.is_found(id) {
        Rank::Matched
    } else {
        match role {
            NodeRole::Hub => Rank::Hub,
            NodeRole::Bridge => Rank::Bridge,
            NodeRole::Leaf => Rank::Leaf,
        }
    }
}

impl<S: 'static> GraphView<S> {
    pub(super) fn metrics(&self, t: &Tokens) -> Metrics {
        let style = TextRole::Caption.style(t, self.class);
        let glyph = style.size * GLYPH_SHARE;
        let line = if style.line_height > 0.0 {
            style.line_height
        } else {
            style.size * LINE_SHARE
        };
        let budget = if glyph > 0.0 {
            (t.layout.space.xxxl * NAME_SPAN / glyph) as usize
        } else {
            LEAST_BUDGET
        };
        Metrics {
            glyph,
            line,
            gap: t.layout.space.xxs,
            budget: budget.max(LEAST_BUDGET),
        }
    }

    fn asks(&self, model: &GraphModel, scene: &Scene<'_>, state: &GraphState) -> Vec<Ask> {
        let mut asks = Vec::new();
        for node in &model.nodes {
            let Some(&(at, radius)) = scene.at.get(node.id.as_str()) else {
                continue;
            };
            if !scene.spotted(&node.id) || !inside(at, self.size) {
                continue;
            }
            let rank = rank(&node.id, node.role, scene, state);
            let wanted = rank != Rank::Leaf
                || model.nodes.len() < FEW_NODES
                || scene.zoom >= LEAF_NAMES_ZOOM
                || scene.lit(&node.id)
                || scene.spotlit();
            if wanted {
                asks.push(Ask {
                    id: node.id.clone(),
                    text: node.label.clone(),
                    at,
                    radius,
                    rank,
                    weight: node.weight,
                });
            }
        }
        for edge in &model.edges {
            let Some(label) = self.extras.edge_label(&edge.from, &edge.to) else {
                continue;
            };
            let (Some(&(a, _)), Some(&(b, _))) = (
                scene.at.get(edge.from.as_str()),
                scene.at.get(edge.to.as_str()),
            ) else {
                continue;
            };
            let touches = scene
                .focus
                .is_some_and(|id| id == edge.from || id == edge.to);
            let shown = scene.spotted(&edge.from) && scene.spotted(&edge.to);
            if shown && (touches || scene.zoom >= EDGE_NAMES_ZOOM) {
                asks.push(Ask {
                    id: format!("{EDGE}{}{BETWEEN}{}", edge.from, edge.to),
                    text: label.to_owned(),
                    at: [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])],
                    radius: 0.0,
                    rank: if touches { Rank::Link } else { Rank::Edge },
                    weight: 0.0,
                });
            }
        }
        asks
    }

    pub(super) fn names(
        &self,
        t: &Tokens,
        model: &GraphModel,
        scene: &Scene<'_>,
        state: &GraphState,
    ) -> Vec<El> {
        let discs: Vec<Disc<'_>> = scene
            .at
            .iter()
            .map(|(id, &(at, radius))| Disc { id, at, radius })
            .collect();
        let segments: Vec<([f32; 2], [f32; 2])> = model
            .edges
            .iter()
            .filter_map(|e| {
                Some((
                    scene.at.get(e.from.as_str())?.0,
                    scene.at.get(e.to.as_str())?.0,
                ))
            })
            .collect();
        let spots = place(
            self.asks(model, scene, state),
            (&discs, &segments),
            &self.metrics(t),
            self.size,
        );
        spots
            .into_iter()
            .map(|spot| {
                let [left, top, wide, high] = spot.rect;
                let base = el()
                    .absolute(left, top)
                    .w(wide)
                    .h(high)
                    .opacity_motion(self.fade(t))
                    .a11y_hidden()
                    .child(caption(t, self.class, spot.text).truncate());
                match spot.id.strip_prefix(EDGE) {
                    Some(ends) => base
                        .key(format!("{}-edge-{ends}", self.key))
                        .radius(t.layout.control_radius)
                        .fill(t.kit.c.surface_raised),
                    None if spot.plate => base
                        .key(format!("{}-name-{}", self.key, spot.id))
                        .radius(t.layout.control_radius)
                        .fill(t.kit.c.bg_base)
                        .opacity(scene.opacity(&spot.id)),
                    None => base
                        .key(format!("{}-name-{}", self.key, spot.id))
                        .opacity(scene.opacity(&spot.id)),
                }
            })
            .collect()
    }
}
