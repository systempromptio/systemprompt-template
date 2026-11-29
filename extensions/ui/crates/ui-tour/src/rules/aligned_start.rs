//! `aligned_start`: the node starts at the anchor's left edge.

use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::layout::{TOLERANCE, one};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlignedStart {
    pub node: String,
    pub anchor: String,
}

impl Check for AlignedStart {
    fn check(&self, got: &Capture) -> Result<(), String> {
        let (node, anchor) = (&self.node, &self.anchor);
        let (n, a) = (
            one(&got.geometry, node)?.rect,
            one(&got.geometry, anchor)?.rect,
        );
        if (n[0] - a[0]).abs() <= TOLERANCE {
            return Ok(());
        }
        Err(format!(
            "layout: {node:?} starts at x {}, {anchor:?} at x {}",
            n[0], a[0]
        ))
    }
}
