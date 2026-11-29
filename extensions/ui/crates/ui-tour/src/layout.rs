//! Where a story's parts are drawn, checked against hand-written rules kept
//! in its expectation: an overlay lined up with its trigger, a body inset in
//! its dialog, a block inside the viewport, a heading larger than the one
//! below it. The tree alone cannot show these, and each was a defect once.

use serde::{Deserialize, Serialize};

use crate::story::SIZE;

// Why: layout rounds to device pixels at scale 2, so edges agree to half a
// point.
const TOLERANCE: f32 = 0.5;

/// What the tour records of one keyed element: the keys of its keyed
/// ancestors and its own, its box `[x, y, w, h]` in points and, for text,
/// its font size.
#[derive(Debug, Clone, PartialEq)]
pub struct Geometry {
    pub chain: Vec<String>,
    pub rect: [f32; 4],
    pub text_size: Option<f32>,
}

fn ends_with(chain: &[String], parts: &[&str]) -> bool {
    chain.len() >= parts.len()
        && chain[chain.len() - parts.len()..]
            .iter()
            .zip(parts)
            .all(|(a, b)| a == b)
}

/// One rule about where parts of a story are drawn: `aligned_start` (the
/// node starts at the anchor's left edge), `below` (under the anchor and
/// overlapping it across), `inset` (at least `min` points inside each side edge
/// of the container), `in_viewport` (wholly inside the story's viewport) and
/// `larger_text` (set in a larger type than `than`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "snake_case", deny_unknown_fields)]
pub enum Rule {
    AlignedStart {
        node: String,
        anchor: String,
    },
    Below {
        node: String,
        anchor: String,
    },
    Inset {
        node: String,
        container: String,
        min: u16,
    },
    InViewport {
        node: String,
    },
    LargerText {
        node: String,
        than: String,
    },
}

// Why: named as a tree node is: the whole key first, else the run of keyed
// ancestors the name gives, and it must pick out exactly one element.
fn one<'a>(geometry: &'a [Geometry], name: &str) -> Result<&'a Geometry, String> {
    let whole: Vec<&Geometry> = geometry
        .iter()
        .filter(|g| g.chain.last().is_some_and(|k| k == name))
        .collect();
    let hits = if whole.is_empty() {
        let parts: Vec<&str> = name.split('/').collect();
        geometry
            .iter()
            .filter(|g| ends_with(&g.chain, &parts))
            .collect()
    } else {
        whole
    };
    match hits.as_slice() {
        [g] => Ok(g),
        [] => Err(format!("layout: no element named {name:?}")),
        _ => Err(format!("layout: {name:?} names more than one element")),
    }
}

fn size(geometry: &[Geometry], key: &str) -> Result<f32, String> {
    one(geometry, key)?
        .text_size
        .ok_or_else(|| format!("layout: {key:?} holds no text"))
}

impl Rule {
    pub fn check(&self, geometry: &[Geometry]) -> Result<(), String> {
        let near = |a: f32, b: f32| (a - b).abs() <= TOLERANCE;
        match self {
            Self::AlignedStart { node, anchor } => {
                let (n, a) = (one(geometry, node)?.rect, one(geometry, anchor)?.rect);
                if near(n[0], a[0]) {
                    return Ok(());
                }
                Err(format!(
                    "layout: {node:?} starts at x {}, {anchor:?} at x {}",
                    n[0], a[0]
                ))
            },
            Self::Below { node, anchor } => {
                let (n, a) = (one(geometry, node)?.rect, one(geometry, anchor)?.rect);
                if n[0] + n[2] <= a[0] || a[0] + a[2] <= n[0] {
                    return Err(format!(
                        "layout: {node:?} spans x {} to {}, clear of {anchor:?} at {} to {}",
                        n[0],
                        n[0] + n[2],
                        a[0],
                        a[0] + a[2]
                    ));
                }
                if n[1] + TOLERANCE < a[1] + a[3] {
                    return Err(format!(
                        "layout: {node:?} starts above the bottom of {anchor:?}"
                    ));
                }
                Ok(())
            },
            Self::Inset {
                node,
                container,
                min,
            } => {
                let (n, c) = (one(geometry, node)?.rect, one(geometry, container)?.rect);
                let min = f32::from(*min);
                let (left, right) = (n[0] - c[0], c[0] + c[2] - (n[0] + n[2]));
                if left + TOLERANCE < min || right + TOLERANCE < min {
                    return Err(format!(
                        "layout: {node:?} is {left} and {right} points inside {container:?}, expected {min}"
                    ));
                }
                Ok(())
            },
            Self::InViewport { node } => {
                let r = one(geometry, node)?.rect;
                let inside = r[0] >= -TOLERANCE
                    && r[1] >= -TOLERANCE
                    && r[0] + r[2] <= SIZE.0 + TOLERANCE
                    && r[1] + r[3] <= SIZE.1 + TOLERANCE;
                if inside {
                    return Ok(());
                }
                Err(format!(
                    "layout: {node:?} at {r:?} leaves the {SIZE:?} viewport"
                ))
            },
            Self::LargerText { node, than } => {
                let (a, b) = (size(geometry, node)?, size(geometry, than)?);
                if a > b {
                    return Ok(());
                }
                Err(format!(
                    "layout: {node:?} is set at {a}, not larger than {than:?} at {b}"
                ))
            },
        }
    }
}
