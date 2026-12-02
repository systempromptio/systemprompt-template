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

use super::draw::{Scene, edges};
use super::host::{GraphHost, GraphIntent};
use super::strings::GraphWords;
use super::{GraphModel, GraphNode, GraphState, NodeRole, layout};
use crate::button::ButtonSize;
use crate::chart::series_color;
use crate::icon_button::{IconButtonKind, IconButtonProps};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{
    Anim, Drag, El, Icon, Key, KeyEvent, MagnifyEvent, Phase, WheelEvent, canvas, col, el, row,
};
use crate::theme::rune_kit::glyphs::{FIT, MINUS, PLUS};
use crate::typography::caption;

// Why: a name under a disc gets this many of the widest space step before
// it is cut short.
const NAME_SPAN: f32 = 3.0;
// Why: Rune's own measure of a precise wheel: this many points of travel
// double the size.
const WHEEL_SPAN: f32 = 200.0;

/// A graph in a box of the caller's size.
pub struct GraphView<S> {
    key: String,
    label: String,
    size: [f32; 2],
    locale: Locale,
    class: SizeClass,
    reduced: bool,
    host: GraphHost<S>,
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
        }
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

    pub fn build(&self, t: &Tokens, model: &GraphModel, state: &GraphState) -> El {
        let [w, h] = self.size;
        let none = t.layout.space.none;
        let root = el()
            .key(self.key.clone())
            .role("group")
            .label(self.label.clone())
            .size(w, h)
            .clip_rounded(t.layout.surface_radius);
        if model.nodes.is_empty() {
            let words = GraphWords::Empty.text(self.locale);
            return root
                .center()
                .child(caption(t, self.class, words).key(format!("{}-empty", self.key)));
        }
        let placed = layout(model, self.size);
        let scene = Scene::new(model, &placed, state, self.size);
        let mut nodes: Vec<&GraphNode> = model.nodes.iter().collect();
        nodes.sort_by(|a, b| a.id.cmp(&b.id));
        nodes.dedup_by(|a, b| a.id == b.id);
        let lines = canvas(edges(t, model, &scene))
            .key(format!("{}-edges", self.key))
            .absolute(none, none)
            .size(w, h)
            .a11y_hidden();
        let discs = el()
            .key(format!("{}-nodes", self.key))
            .absolute(none, none)
            .size(w, h)
            .focus_group()
            .children(nodes.iter().filter_map(|n| self.node(t, n, &scene)));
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
        .children(nodes.iter().filter_map(|n| self.name(t, n, &scene)))
        .child(discs)
        .child(self.controls(t))
    }

    fn fade(&self, t: &Tokens) -> Anim {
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

    fn node(&self, t: &Tokens, node: &GraphNode, scene: &Scene<'_>) -> Option<El> {
        let &(at, radius) = scene.at.get(node.id.as_str())?;
        let selected = scene.selected == Some(node.id.as_str());
        let (press, keys, access) = (self.host.clone(), self.host.clone(), self.host.access);
        let (id, hovered) = (node.id.clone(), node.id.clone());
        let mut disc = el()
            .key(format!("{}-node-{}", self.key, node.id))
            .role("button")
            .label(node.label.clone())
            .absolute(at[0] - radius, at[1] - radius)
            .size(radius * 2.0, radius * 2.0)
            .radius(t.layout.radius_full)
            .fill(series_color(t, node.tone))
            .opacity(scene.opacity(&node.id))
            .opacity_motion(self.fade(t))
            .focusable(true)
            .focus_selected(selected)
            .press_on_return()
            .on_press(move |s: &mut S| {
                let intent = if (press.access)(s).select(&id) {
                    GraphIntent::Select(id.clone())
                } else {
                    GraphIntent::Clear
                };
                press.send(s, intent);
            })
            .on_hover_change(move |s: &mut S, inside, _| access(s).hover(&hovered, inside))
            .on_key(move |s: &mut S, ev: &KeyEvent, _| {
                let graph = (keys.access)(s);
                match &ev.key {
                    Key::Escape => return keys.let_go(s),
                    Key::Text(typed) => match typed.as_str() {
                        "+" | "=" => graph.zoom_in(),
                        "-" => graph.zoom_out(),
                        "0" => graph.reset(),
                        _ => return false,
                    },
                    _ => return false,
                }
                true
            });
        if selected {
            disc = disc.border(t.icons.stroke, t.kit.c.text_base);
        }
        if node.role == NodeRole::Leaf {
            disc = disc.help(node.label.clone());
        }
        Some(crate::focus::ring(t, disc))
    }

    // Why: a hub or a bridge is named under its disc, and a leaf only
    // while it is the one emphasised; the disc carries the name for a
    // reader, so the words under it are hidden from one.
    fn name(&self, t: &Tokens, node: &GraphNode, scene: &Scene<'_>) -> Option<El> {
        let &(at, radius) = scene.at.get(node.id.as_str())?;
        if node.role == NodeRole::Leaf && scene.focus != Some(node.id.as_str()) {
            return None;
        }
        let space = &t.layout.space;
        let width = space.xxxl * NAME_SPAN;
        Some(
            col()
                .key(format!("{}-name-{}", self.key, node.id))
                .absolute(at[0] - width / 2.0, at[1] + radius + space.xxs)
                .w(width)
                .items_center()
                .opacity(scene.opacity(&node.id))
                .opacity_motion(self.fade(t))
                .a11y_hidden()
                .child(caption(t, self.class, node.label.clone()).truncate()),
        )
    }

    fn controls(&self, t: &Tokens) -> El {
        let space = &t.layout.space;
        let access = self.host.access;
        let size = if self.class.is_compact() {
            ButtonSize::Medium
        } else {
            ButtonSize::Small
        };
        let button =
            |name: &str, glyph: &'static Icon, word: GraphWords, act: fn(&mut GraphState)| {
                IconButtonProps::new(
                    format!("{}-{name}", self.key),
                    glyph,
                    word.text(self.locale),
                )
                .kind(IconButtonKind::Ghost)
                .size(size)
                .view(t, move |s: &mut S| act(access(s)))
            };
        row()
            .key(format!("{}-zoom", self.key))
            .role("toolbar")
            .label(GraphWords::Zoom.text(self.locale))
            .absolute(space.xs, space.xs)
            .gap(space.xxs)
            .radius(t.layout.control_radius)
            .fill(t.kit.c.surface_raised)
            .child(button(
                "zoom-in",
                &PLUS,
                GraphWords::ZoomIn,
                GraphState::zoom_in,
            ))
            .child(button(
                "zoom-out",
                &MINUS,
                GraphWords::ZoomOut,
                GraphState::zoom_out,
            ))
            .child(button(
                "zoom-reset",
                &FIT,
                GraphWords::Reset,
                GraphState::reset,
            ))
    }
}
