//! `in_viewport`: the node is wholly inside the viewport of the cell it was
//! captured in.

use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::layout::{TOLERANCE, one};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InViewport {
    pub node: String,
}

impl Check for InViewport {
    fn check(&self, got: &Capture) -> Result<(), String> {
        let node = &self.node;
        let r = one(&got.geometry, node)?.rect;
        let (w, h) = got.viewport;
        let inside = r[0] >= -TOLERANCE
            && r[1] >= -TOLERANCE
            && r[0] + r[2] <= w + TOLERANCE
            && r[1] + r[3] <= h + TOLERANCE;
        if inside {
            return Ok(());
        }
        Err(format!(
            "layout: {node:?} at {r:?} leaves the {:?} viewport",
            got.viewport
        ))
    }
}
