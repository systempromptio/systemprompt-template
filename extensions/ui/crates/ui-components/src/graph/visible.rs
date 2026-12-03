//! The part of a graph left showing once hubs fold, and the neighbourhood a
//! focus reaches.

use std::collections::{BTreeMap, BTreeSet};

use super::{EdgeStyle, FocusDepth, GraphEdge, GraphModel, NodeRole, neighbours};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct VisibleGraph {
    pub model: GraphModel,
    pub hidden: BTreeMap<String, usize>,
}

impl VisibleGraph {
    #[must_use]
    pub fn hidden_under(&self, id: &str) -> usize {
        self.hidden.get(id).copied().unwrap_or_default()
    }
}

#[must_use]
pub fn visible_subgraph(
    model: &GraphModel,
    collapsible: &BTreeSet<String>,
    expanded: &BTreeSet<String>,
) -> VisibleGraph {
    let folded: BTreeMap<usize, &str> = model
        .nodes
        .iter()
        .filter(|n| {
            n.role == NodeRole::Hub && collapsible.contains(&n.id) && !expanded.contains(&n.id)
        })
        .map(|n| (n.group, n.id.as_str()))
        .collect();
    let mut owner: BTreeMap<&str, &str> = BTreeMap::new();
    let mut hidden: BTreeMap<String, usize> = BTreeMap::new();
    for node in &model.nodes {
        if node.role != NodeRole::Leaf {
            continue;
        }
        if let Some(hub) = folded.get(&node.group)
            && owner.insert(node.id.as_str(), hub).is_none()
        {
            *hidden.entry((*hub).to_owned()).or_default() += 1;
        }
    }
    let end = |id: &str| {
        owner
            .get(id)
            .map_or_else(|| id.to_owned(), |hub| (*hub).to_owned())
    };
    let mut seen = BTreeSet::new();
    let mut edges = Vec::new();
    for edge in &model.edges {
        let (from, to) = (end(&edge.from), end(&edge.to));
        if from == to || !seen.insert((from.clone(), to.clone(), edge.style == EdgeStyle::Dashed)) {
            continue;
        }
        edges.push(GraphEdge {
            from,
            to,
            style: edge.style,
        });
    }
    let tied: BTreeSet<&str> = edges
        .iter()
        .flat_map(|e| [e.from.as_str(), e.to.as_str()])
        .collect();
    let had: BTreeSet<&str> = model
        .edges
        .iter()
        .flat_map(|e| [e.from.as_str(), e.to.as_str()])
        .collect();
    let nodes = model
        .nodes
        .iter()
        .filter(|n| !owner.contains_key(n.id.as_str()))
        .filter(|n| {
            n.role != NodeRole::Bridge
                || tied.contains(n.id.as_str())
                || !had.contains(n.id.as_str())
        })
        .cloned()
        .collect();
    VisibleGraph {
        model: GraphModel { nodes, edges },
        hidden,
    }
}

#[must_use]
pub fn neighbourhood(model: &GraphModel, id: &str, depth: FocusDepth) -> BTreeSet<String> {
    let mut reached = BTreeSet::from([id.to_owned()]);
    let mut frontier = vec![id.to_owned()];
    for _ in 0..depth.hops() {
        let mut next = Vec::new();
        for at in &frontier {
            for other in neighbours(model, at) {
                if reached.insert(other.clone()) {
                    next.push(other);
                }
            }
        }
        frontier = next;
    }
    reached
}
