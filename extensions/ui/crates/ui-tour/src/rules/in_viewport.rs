//! The node is wholly inside the viewport of the cell it was
//! captured in.

use crate::error::RuleViolation;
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
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        let node = &self.node;
        let r = one(&got.geometry, node)?.rect;
        let [left, top, width, height] = r;
        let (view_w, view_h) = got.viewport;
        let inside = left >= -TOLERANCE
            && top >= -TOLERANCE
            && left + width <= view_w + TOLERANCE
            && top + height <= view_h + TOLERANCE;
        if inside {
            return Ok(());
        }
        Err(RuleViolation::new(format!(
            "layout: {node:?} at {r:?} leaves the {:?} viewport",
            got.viewport
        )))
    }
}
