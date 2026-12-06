//! A graph drawn: the edges on one canvas, each node a disc placed over it
//! that a press or Return selects, hubs and bridges named under their
//! discs, and the zoom buttons in the corner.
//!
//! The selected node (else the one under the pointer) and its neighbours
//! stay whole while the rest fall back. A drag on the ground pans and a
//! press there lets the selection go; a notched wheel, a pinch, the buttons
//! and `+`, `-` and `0` on a focused node zoom, and a trackpad's two
//! fingers pan. Arrows move between nodes in id order. Under reduced motion
//! the fall-back lands at once.

use std::rc::Rc;

use super::draw::{Scene, edges};
use super::framing::framed;
use super::host::GraphHost;
use super::strings::GraphWords;
use super::{
    GraphExtras, GraphLayout, GraphModel, GraphNode, GraphState, fit, layout_with, neighbourhood,
    visible_subgraph,
};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{Anim, Drag, El, MagnifyEvent, Phase, WheelEvent, canvas, el};
use crate::typography::caption;
// Why: Rune's own measure of a precise wheel: this many points of travel
// double the size.
const WHEEL_SPAN: f32 = 200.0;

/// A graph in a box of the caller's size.
pub struct GraphView<S> {
    pub(super) key: String,
    label: String,
    pub(super) size: [f32; 2],
    pub(super) locale: Locale,
    pub(super) class: SizeClass,
    pub(super) reduced: bool,
    pub(super) host: GraphHost<S>,
    pub(super) extras: GraphExtras,
    fill: Option<f32>,
}

const SETTLE: f32 = 0.5;

pub(super) struct Frame {
    pub model: GraphModel,
    pub placed: GraphLayout,
    pub size: [f32; 2],
}

crate::opaque_debug!(GraphView<S>; S);

impl<S: 'static> GraphView<S> {
    // Why: `size` is the room the graph is given, width then height; the
    // nodes are placed in it, so the caller measures it.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        size: [f32; 2],
        host: GraphHost<S>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            size,
            locale: Locale::En,
            class: SizeClass::Regular,
            reduced: false,
            host,
            extras: GraphExtras::default(),
            fill: None,
        }
    }

    // Why: the graph takes the room its column gives it, at least `least`
    // tall; `size` is then only the first frame's guess until the box is
    // measured.
    #[must_use]
    pub const fn fill(mut self, least: f32) -> Self {
        self.fill = Some(least);
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    // Why: pass `Cx::is_reduced_motion`: a node then falls back at once.
    #[must_use]
    pub const fn reduced_motion(mut self, reduced: bool) -> Self {
        self.reduced = reduced;
        self
    }

    #[must_use]
    pub fn extras(mut self, extras: GraphExtras) -> Self {
        self.extras = extras;
        self
    }

    pub fn build(&self, t: &Tokens, model: &GraphModel, state: &GraphState) -> El {
        let Some(least) = self.fill else {
            return self.drawn(t, model, state);
        };
        let sized = Self {
            key: self.key.clone(),
            label: self.label.clone(),
            size: state.room.unwrap_or(self.size),
            locale: self.locale,
            class: self.class,
            reduced: self.reduced,
            host: self.host.clone(),
            extras: self.extras.clone(),
            fill: None,
        };
        let access = self.host.access;
        sized
            .drawn(t, model, state)
            .w_full()
            .grow(1.0)
            .min_h(least)
            .on_layout(move |s: &mut S, rect: [f32; 4]| {
                let graph = access(s);
                let moved = graph.room.is_none_or(|[w, h]| {
                    (w - rect[2]).abs() > SETTLE || (h - rect[3]).abs() > SETTLE
                });
                if moved && rect[2] > 0.0 && rect[3] > 0.0 {
                    graph.room = Some([rect[2], rect[3]]);
                }
            })
    }

    fn drawn(&self, t: &Tokens, model: &GraphModel, state: &GraphState) -> El {
        let [w, h] = self.size;
        let none = t.layout.space.none;
        let root = el()
            .key(self.key.clone())
            .role("group")
            .label(self.label.clone())
            .description(GraphWords::Keys.text(self.locale))
            .size(w, h)
            .clip_rounded(t.layout.surface_radius);
        if model.nodes.is_empty() {
            let words = GraphWords::Empty.text(self.locale);
            return root
                .center()
                .child(caption(t, self.class, words).key(format!("{}-empty", self.key)));
        }
        let visible = visible_subgraph(model, &self.extras.collapsible, &state.expanded);
        let frame = Rc::new(Frame {
            placed: self.placed(t, &visible.model),
            model: visible.model.clone(),
            size: self.size,
        });
        let shown = self.shown(&frame.model, &frame.placed, state);
        let most = if self.class.is_compact() {
            f32::INFINITY
        } else {
            self.class.rows(t).control
        };
        let scene = Scene::new(&frame.model, &frame.placed, &shown, self.size).held_to(most);
        let mut nodes: Vec<&GraphNode> = frame.model.nodes.iter().collect();
        nodes.sort_by(|a, b| a.id.cmp(&b.id));
        nodes.dedup_by(|a, b| a.id == b.id);
        let lines = canvas(edges(t, &frame.model, &scene))
            .key(format!("{}-edges", self.key))
            .absolute(none, none)
            .size(w, h)
            .a11y_hidden();
        let discs = el()
            .key(format!("{}-nodes", self.key))
            .absolute(none, none)
            .size(w, h)
            .focus_group()
            .children(nodes.iter().filter_map(|n| self.node(t, n, &scene, &frame)));
        let badges: Vec<El> = nodes
            .iter()
            .filter_map(|n| self.badge(t, n, &scene, visible.hidden_under(&n.id)))
            .collect();
        let access = self.host.access;
        root.on_wheel(move |s: &mut S, e: WheelEvent, _| {
            let graph = access(s);
            if e.precise || e.touch {
                if e.mods.cmd {
                    graph.zoom_by(1.0 + e.dy / WHEEL_SPAN);
                } else {
                    graph.pan_by(e.dx, e.dy);
                }
            } else if e.dy > 0.0 {
                graph.zoom_in();
            } else if e.dy < 0.0 {
                graph.zoom_out();
            }
            true
        })
        .on_magnify(move |s: &mut S, e: MagnifyEvent, _| {
            access(s).zoom_by(1.0 + e.delta);
            true
        })
        .child(self.ground(t))
        .child(lines)
        .children(self.names(t, &frame.model, &scene, state))
        .child(discs)
        .children(badges)
        .child(self.controls(t, state))
        .children(self.legend(t))
    }

    fn shown(&self, model: &GraphModel, placed: &GraphLayout, state: &GraphState) -> GraphState {
        let mut shown = state.clone();
        let untouched = state.pan.iter().all(|v| v.abs() < f32::EPSILON)
            && (state.zoom - 1.0).abs() < f32::EPSILON;
        if let Some((id, depth)) = state.spotlight.as_ref().filter(|_| untouched)
            && let Some((pan, zoom)) = fit(placed, &neighbourhood(model, id, *depth), self.size)
        {
            shown.pan = pan;
            shown.zoom = zoom;
        }
        shown
    }

    fn placed(&self, t: &Tokens, model: &GraphModel) -> GraphLayout {
        let [wide, high] = self.size;
        let top = self.chrome_reach(t).min(high / 2.0);
        let inner = [wide, high - top];
        let mut placed = framed(
            layout_with(self.extras.layout, model, inner),
            inner,
            (t.layout.space.xl, self.metrics(t).line),
        );
        for at in placed.points.values_mut() {
            at[1] += top;
        }
        placed
    }

    pub(super) fn fade(&self, t: &Tokens) -> Anim {
        if self.reduced {
            Anim::INSTANT
        } else {
            Anim::from(t.motion.control)
        }
    }

    // Why: the ground under the nodes: a drag moves the view, and a press
    // that travels less than the smallest space step is a press, which
    // lets the selection go.
    fn ground(&self, t: &Tokens) -> El {
        let [w, h] = self.size;
        let space = &t.layout.space;
        let (none, slop) = (space.none, space.xxs);
        let host = self.host.clone();
        el().key(format!("{}-ground", self.key))
            .absolute(none, none)
            .size(w, h)
            .on_drag(move |s: &mut S, d: &mut Drag, _| {
                let graph = (host.access)(s);
                match d.phase {
                    Phase::Down => graph.grab(),
                    Phase::Move => graph.drag_to(d.dx, d.dy),
                    Phase::Up => {
                        let [dx, dy] = graph.release();
                        if dx.abs().max(dy.abs()) < slop {
                            host.let_go(s);
                        }
                    },
                }
            })
    }
}
