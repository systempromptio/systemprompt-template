//! One node drawn: its disc, what it announces and what its keys do.

use std::rc::Rc;

use super::draw::Scene;
use super::host::{GraphHost, GraphIntent};
use super::nav::targets;
use super::strings::GraphWords;
use super::view::Frame;
use super::{GraphNode, GraphState, GraphView, NodeRole, neighbourhood, neighbours};
use crate::chart::series_color;
use crate::locale::{Catalogue, Plural, fill};
use crate::theme::Tokens;
use crate::theme::rune::{El, Key, KeyEvent, el};

fn fit_or_reset(graph: &mut GraphState, frame: &Frame) {
    if let Some((id, depth)) = graph.spotlight.clone() {
        let set = neighbourhood(&frame.model, &id, depth);
        if graph.fit_to(&frame.placed, &set, frame.size) {
            return;
        }
    }
    graph.reset();
}

const fn heading(key: &Key) -> Option<usize> {
    match key {
        Key::Left => Some(0),
        Key::Right => Some(1),
        Key::Up => Some(2),
        Key::Down => Some(3),
        _ => None,
    }
}

struct Keys<S> {
    host: GraphHost<S>,
    id: String,
    towards: [Option<String>; 4],
    folds: bool,
    frame: Rc<Frame>,
}

impl<S> Keys<S> {
    fn respond(&self, s: &mut S, ev: &KeyEvent) -> bool {
        let graph = (self.host.access)(s);
        if let Some(way) = heading(&ev.key) {
            let Some(to) = self.towards[way].clone() else {
                return false;
            };
            graph.selected = Some(to.clone());
            self.host.send(s, GraphIntent::Select(to));
            return true;
        }
        let typed = match &ev.key {
            Key::Escape => {
                if graph.clear_focus() {
                    graph.reset();
                    self.host.send(s, GraphIntent::ClearFocus);
                    return true;
                }
                return self.host.let_go(s);
            },
            Key::Text(typed) => typed.to_lowercase(),
            _ => return false,
        };
        let intent = match typed.as_str() {
            "+" | "=" => {
                graph.zoom_in();
                None
            },
            "-" => {
                graph.zoom_out();
                None
            },
            "0" => {
                fit_or_reset(graph, &self.frame);
                None
            },
            "e" if self.folds => Some(if graph.toggle_expanded(&self.id) {
                GraphIntent::Expand(self.id.clone())
            } else {
                GraphIntent::Collapse(self.id.clone())
            }),
            "f" => Some(self.spotlight(graph)),
            _ => return false,
        };
        if let Some(intent) = intent {
            self.host.send(s, intent);
        }
        true
    }

    fn spotlight(&self, graph: &mut GraphState) -> GraphIntent {
        if let Some(depth) = graph.cycle_focus(&self.id) {
            let set = neighbourhood(&self.frame.model, &self.id, depth);
            graph.fit_to(&self.frame.placed, &set, self.frame.size);
            GraphIntent::Focus(self.id.clone())
        } else {
            graph.reset();
            GraphIntent::ClearFocus
        }
    }
}

impl<S: 'static> GraphView<S> {
    fn describe(&self, node: &GraphNode, frame: &Frame) -> String {
        let role = match node.role {
            NodeRole::Hub => GraphWords::RoleHub,
            NodeRole::Leaf => GraphWords::RoleLeaf,
            NodeRole::Bridge => GraphWords::RoleBridge,
        }
        .text(self.locale);
        let group = self
            .extras
            .group_names
            .get(&node.group)
            .cloned()
            .unwrap_or_else(|| {
                let number = (node.group + 1).to_string();
                fill(GraphWords::Group.text(self.locale), &[("number", &number)])
            });
        let degree = neighbours(&frame.model, &node.id).len() as u64;
        Plural::new(GraphWords::DescribeOne, GraphWords::DescribeOther).say(
            self.locale,
            degree,
            &[("name", &node.label), ("role", role), ("group", &group)],
        )
    }

    pub(super) fn node(
        &self,
        t: &Tokens,
        node: &GraphNode,
        scene: &Scene<'_>,
        frame: &Rc<Frame>,
    ) -> Option<El> {
        let &(at, radius) = scene.at.get(node.id.as_str())?;
        let selected = scene.selected == Some(node.id.as_str());
        let (press, access) = (self.host.clone(), self.host.access);
        let (id, hovered) = (node.id.clone(), node.id.clone());
        let keys = Keys {
            host: self.host.clone(),
            id: node.id.clone(),
            towards: targets(&frame.model, &scene.at, &node.id),
            folds: node.role == NodeRole::Hub && self.extras.collapsible.contains(&node.id),
            frame: Rc::clone(frame),
        };
        let mut disc = el()
            .key(format!("{}-node-{}", self.key, node.id))
            .role("button")
            .label(node.label.clone())
            .description(self.describe(node, frame))
            .help(node.label.clone())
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
            .on_key(move |s: &mut S, ev: &KeyEvent, _| keys.respond(s, ev));
        if selected {
            disc = disc.border(t.icons.stroke, t.kit.c.text_base);
        }
        Some(crate::focus::ring(t, disc))
    }
}
