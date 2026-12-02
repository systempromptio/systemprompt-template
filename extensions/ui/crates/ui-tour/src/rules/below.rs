//! The node is under the anchor and overlaps it across.

use crate::error::RuleViolation;
use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::layout::{TOLERANCE, one};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Below {
    pub node: String,
    pub anchor: String,
}

impl Check for Below {
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        let (node, anchor) = (&self.node, &self.anchor);
        let (n, a) = (
            one(&got.geometry, node)?.rect,
            one(&got.geometry, anchor)?.rect,
        );
        if n[0] + n[2] <= a[0] || a[0] + a[2] <= n[0] {
            return Err(RuleViolation::new(format!(
                "layout: {node:?} spans x {} to {}, clear of {anchor:?} at {} to {}",
                n[0],
                n[0] + n[2],
                a[0],
                a[0] + a[2]
            )));
        }
        if n[1] + TOLERANCE < a[1] + a[3] {
            return Err(RuleViolation::new(format!(
                "layout: {node:?} starts above the bottom of {anchor:?}"
            )));
        }
        Ok(())
    }
}
