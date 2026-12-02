//! At least `min` keyed rows of `list` are wholly in view,
//! inside the list's visible part and the viewport.

use crate::error::RuleViolation;
use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::layout::{TOLERANCE, children, one};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowsVisible {
    pub list: String,
    pub min: u16,
}

fn holds(outer: [f32; 4], r: [f32; 4]) -> bool {
    r[0] + TOLERANCE >= outer[0]
        && r[1] + TOLERANCE >= outer[1]
        && r[0] + r[2] <= outer[0] + outer[2] + TOLERANCE
        && r[1] + r[3] <= outer[1] + outer[3] + TOLERANCE
}

impl Check for RowsVisible {
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        let list = one(&got.geometry, &self.list)?.visible;
        let view = [0.0, 0.0, got.viewport.0, got.viewport.1];
        let shown = children(&got.geometry, &self.list)?
            .iter()
            .filter(|r| holds(list, r.rect) && holds(view, r.rect))
            .count();
        if shown < usize::from(self.min) {
            return Err(RuleViolation::new(format!(
                "layout: {shown} rows of {:?} are in view, expected at least {}",
                self.list, self.min
            )));
        }
        Ok(())
    }
}
