//! What a graph draws under its nodes: where each node is on this frame,
//! which of them the selection or the pointer lights, and the edges as one
//! shape. Rune's shapes have no dashed stroke, so a dashed edge is short
//! lines.

use std::collections::{BTreeMap, BTreeSet};

use super::{EdgeStyle, GraphLayout, GraphModel, GraphState, neighbourhood, neighbours};
use crate::theme::Tokens;
use crate::theme::rune::{LineCap, Shape};

// Why: a dash and the space after it, in widths of the line.
const DASH: f32 = 3.0;
const DASH_GAP: f32 = 2.5;
// Why: no edge is cut into more dashes than this, however far it is
// zoomed.
const MOST_DASHES: usize = 256;
// Why: how much of itself a node away from the lit ones keeps.
const DIM: f32 = 0.3;
const FADED: f32 = 0.12;

// Why: one frame of the graph: each node's centre and radius as drawn, the
// node the view emphasises, and it with its neighbours.
pub(super) struct Scene<'a> {
    pub at: BTreeMap<&'a str, ([f32; 2], f32)>,
    pub focus: Option<&'a str>,
    pub selected: Option<&'a str>,
    pub zoom: f32,
    lit: BTreeSet<String>,
    spot: Option<BTreeSet<String>>,
    matches: Option<BTreeSet<String>>,
}

impl<'a> Scene<'a> {
    pub(super) fn new(
        model: &'a GraphModel,
        placed: &GraphLayout,
        state: &'a GraphState,
        size: [f32; 2],
    ) -> Self {
        let at: BTreeMap<&str, ([f32; 2], f32)> = model
            .nodes
            .iter()
            .filter_map(|n| {
                let p = placed.point(&n.id)?;
                let radius = placed.radius(&n.id) * state.zoom;
                Some((n.id.as_str(), (state.place(p, size), radius)))
            })
            .collect();
        let known = |id: &&str| at.contains_key(*id);
        let focus = state.focus().filter(known);
        let lit = focus.map_or_else(BTreeSet::new, |id| {
            let mut set = neighbours(model, id);
            set.insert(id.to_owned());
            set
        });
        let spot = state
            .spotlight
            .as_ref()
            .filter(|(id, _)| at.contains_key(id.as_str()))
            .map(|(id, depth)| neighbourhood(model, id, *depth));
        Self {
            focus,
            selected: state.selected.as_deref().filter(known),
            zoom: state.zoom,
            at,
            lit,
            spot,
            matches: state.matches.clone(),
        }
    }

    // Why: a disc is a pressable control, so on a pointer no zoom or weight
    // draws one past the class's control height (N9); on a phone it keeps
    // its weighted size above the touch minimum.
    pub(super) fn held_to(mut self, most: f32) -> Self {
        for (_, radius) in self.at.values_mut() {
            *radius = radius.min(most / 2.0);
        }
        self
    }

    // Why: with a node emphasised, it and its neighbours stay whole and
    // every other node falls back.
    pub(super) fn opacity(&self, id: &str) -> f32 {
        let lit = if self.focus.is_none() || self.lit.contains(id) {
            1.0
        } else {
            DIM
        };
        let found = if self.is_found(id) == Some(false) {
            DIM
        } else {
            1.0
        };
        let spotted = if self.spotted(id) { 1.0 } else { FADED };
        lit.min(found).min(spotted)
    }

    pub(super) fn spotted(&self, id: &str) -> bool {
        self.spot.as_ref().is_none_or(|set| set.contains(id))
    }

    pub(super) fn is_found(&self, id: &str) -> Option<bool> {
        self.matches.as_ref().map(|set| set.contains(id))
    }

    pub(super) fn lit(&self, id: &str) -> bool {
        self.lit.contains(id)
    }

    pub(super) const fn spotlit(&self) -> bool {
        self.spot.is_some()
    }
}

// Why: every edge from the rim of one node to the rim of the other: the
// emphasised node's own edges in the text colour at the stroke's weight,
// the rest hairlines, fainter while a node is emphasised.
pub(super) fn edges(t: &Tokens, model: &GraphModel, scene: &Scene<'_>) -> Shape {
    let c = &t.kit.c;
    let mut shape = Shape::new();
    for edge in &model.edges {
        let (Some(&(a, ra)), Some(&(b, rb))) = (
            scene.at.get(edge.from.as_str()),
            scene.at.get(edge.to.as_str()),
        ) else {
            continue;
        };
        let lit = scene
            .focus
            .is_some_and(|id| id == edge.from || id == edge.to);
        let (width, ink) = if lit {
            (t.icons.stroke, c.text_base)
        } else if scene.focus.is_some() || !(scene.spotted(&edge.from) && scene.spotted(&edge.to)) {
            (t.layout.hairline, c.border_base)
        } else {
            (t.layout.hairline, c.border_strong)
        };
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = dx.hypot(dy);
        if !length.is_finite() || length <= ra + rb {
            continue;
        }
        let along = |d: f32| {
            [
                (dx / length).mul_add(d, a[0]),
                (dy / length).mul_add(d, a[1]),
            ]
        };
        let (start, end) = (ra, length - rb);
        match edge.style {
            EdgeStyle::Solid => {
                shape = shape.line(along(start), along(end), width, LineCap::Round, ink);
            },
            EdgeStyle::Dashed => {
                let (dash, period) = (width * DASH, width * (DASH + DASH_GAP));
                if period <= 0.0 {
                    continue;
                }
                let dashes = (((end - start) / period).ceil() as usize).min(MOST_DASHES);
                for i in 0..dashes {
                    let from = period.mul_add(i as f32, start);
                    let to = (from + dash).min(end);
                    shape = shape.line(along(from), along(to), width, LineCap::Butt, ink);
                }
            },
        }
    }
    shape
}
