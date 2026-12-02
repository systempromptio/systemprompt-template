//! The node is at least `min` points inside each side edge of its
//! container.

use crate::error::RuleViolation;
use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::layout::{TOLERANCE, one};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inset {
    pub node: String,
    pub container: String,
    pub min: u16,
}

impl Check for Inset {
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        let (node, container) = (&self.node, &self.container);
        let (n, c) = (
            one(&got.geometry, node)?.rect,
            one(&got.geometry, container)?.rect,
        );
        let min = f32::from(self.min);
        let (left, right) = (n[0] - c[0], c[0] + c[2] - (n[0] + n[2]));
        if left + TOLERANCE < min || right + TOLERANCE < min {
            return Err(RuleViolation::new(format!(
                "layout: {node:?} is {left} and {right} points inside {container:?}, expected {min}"
            )));
        }
        Ok(())
    }
}
