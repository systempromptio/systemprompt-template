//! A node-link graph: what it draws (nodes in clusters, the edges between
//! them), the view's own state (pan, zoom, the selected and the hovered
//! node), and who a node is joined to.
//!
//! A hub is a cluster's centre, a leaf orbits the hub of its group, and a
//! bridge sits between the clusters it joins. Where each lands is
//! [`layout`], a pure function of the model and the box; [`GraphView`]
//! draws it.

mod bridges;
mod chrome;
mod cluster;
mod draw;
mod explore;
mod extras;
mod framing;
mod host;
mod labels;
mod layout;
mod names;
mod nav;
mod node;
mod strings;
mod view;
mod visible;

pub use cluster::{clustered, layout_with};
pub use explore::fit;
pub use extras::{FocusDepth, GraphExtras, LayoutKind, LegendEntry, LegendMark};
pub use host::{GraphHost, GraphIntent};
pub use layout::{GraphLayout, layout};
pub use view::GraphView;
pub use visible::{VisibleGraph, neighbourhood, visible_subgraph};

use std::collections::BTreeSet;

#[cfg(test)]
mod explore_tests;
#[cfg(test)]
mod fit_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_explore_tests;
#[cfg(test)]
mod view_tests;

// Why: the least and most a graph magnifies, and one step of the buttons
// and keys: half size still shows every cluster, four times separates the
// leaves of a crowded one.
const ZOOM_MIN: f32 = 0.5;
const ZOOM_MAX: f32 = 4.0;
const ZOOM_STEP: f32 = 1.25;

/// What a node is to its cluster.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NodeRole {
    Hub,
    #[default]
    Leaf,
    Bridge,
}

/// How an edge is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EdgeStyle {
    #[default]
    Solid,
    Dashed,
}

/// One node: `group` is the cluster it belongs to (a hub's own), `tone`
/// its place in the theme's categorical colours, and `weight` its size
/// beside others of its role, 1 being the usual.
#[derive(Debug, Clone, PartialEq)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub group: usize,
    pub role: NodeRole,
    pub tone: usize,
    pub weight: f32,
}

/// A line between two nodes, named by their ids.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub style: EdgeStyle,
}

/// The nodes and the edges between them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GraphModel {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

/// Where the view looks and what it marks. The caller keeps one and hands
/// the view a way to reach it.
#[derive(Debug, Clone, PartialEq)]
pub struct GraphState {
    pub pan: [f32; 2],
    pub zoom: f32,
    pub selected: Option<String>,
    pub hovered: Option<String>,
    pub expanded: BTreeSet<String>,
    pub spotlight: Option<(String, FocusDepth)>,
    pub matches: Option<BTreeSet<String>>,
    pub room: Option<[f32; 2]>,
    grip: Option<[f32; 2]>,
}

impl Default for GraphState {
    fn default() -> Self {
        Self {
            pan: [0.0; 2],
            zoom: 1.0,
            selected: None,
            hovered: None,
            expanded: BTreeSet::new(),
            spotlight: None,
            matches: None,
            room: None,
            grip: None,
        }
    }
}

impl GraphState {
    // Why: a press on the selected node lets it go; the answer is whether
    // `id` is selected afterwards.
    pub fn select(&mut self, id: &str) -> bool {
        if self.selected.as_deref() == Some(id) {
            self.selected = None;
            false
        } else {
            self.selected = Some(id.to_owned());
            true
        }
    }

    // Why: the answer is whether a node was selected.
    pub fn clear_selection(&mut self) -> bool {
        self.selected.take().is_some()
    }

    // Why: the pointer came over `id` or left it; a leave that arrives
    // after the next node's enter leaves that node hovered.
    pub fn hover(&mut self, id: &str, inside: bool) {
        if inside {
            self.hovered = Some(id.to_owned());
        } else if self.hovered.as_deref() == Some(id) {
            self.hovered = None;
        }
    }

    // Why: the node the view emphasises: the selected one, else the one
    // under the pointer.
    #[must_use]
    pub fn focus(&self) -> Option<&str> {
        self.selected.as_deref().or(self.hovered.as_deref())
    }

    pub fn pan_by(&mut self, dx: f32, dy: f32) {
        if dx.is_finite() && dy.is_finite() {
            self.pan = [self.pan[0] + dx, self.pan[1] + dy];
        }
    }

    pub fn zoom_by(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.zoom = (self.zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        }
    }

    pub fn zoom_in(&mut self) {
        self.zoom_by(ZOOM_STEP);
    }

    pub fn zoom_out(&mut self) {
        self.zoom_by(ZOOM_STEP.recip());
    }

    // Why: back to the whole graph, centred.
    pub const fn reset(&mut self) {
        self.pan = [0.0; 2];
        self.zoom = 1.0;
        self.grip = None;
    }

    // Why: a drag reports its travel since the press, so the press keeps
    // where the pan was.
    pub const fn grab(&mut self) {
        self.grip = Some(self.pan);
    }

    pub fn drag_to(&mut self, dx: f32, dy: f32) {
        if let Some([x, y]) = self.grip
            && dx.is_finite()
            && dy.is_finite()
        {
            self.pan = [x + dx, y + dy];
        }
    }

    // Why: the answer is how far the drag took the pan, so a press that
    // went nowhere can be told from a drag.
    pub fn release(&mut self) -> [f32; 2] {
        self.grip
            .take()
            .map_or([0.0; 2], |[x, y]| [self.pan[0] - x, self.pan[1] - y])
    }

    // Why: a laid-out point as drawn: scaled about the box's centre, then
    // moved by the pan.
    #[must_use]
    pub fn place(&self, [x, y]: [f32; 2], [w, h]: [f32; 2]) -> [f32; 2] {
        let (cx, cy) = (w / 2.0, h / 2.0);
        [
            (x - cx).mul_add(self.zoom, cx) + self.pan[0],
            (y - cy).mul_add(self.zoom, cy) + self.pan[1],
        ]
    }
}

// Why: every node an edge joins to `id`, whichever way the edge runs,
// `id` itself left out.
#[must_use]
pub fn neighbours(model: &GraphModel, id: &str) -> BTreeSet<String> {
    model
        .edges
        .iter()
        .filter_map(|e| {
            if e.from == id {
                Some(&e.to)
            } else if e.to == id {
                Some(&e.from)
            } else {
                None
            }
        })
        .filter(|other| other.as_str() != id)
        .cloned()
        .collect()
}
