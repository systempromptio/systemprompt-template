//! Every keyed row of `list` is between `min` and `max`
//! points tall, the density the web console's rows keep.

use crate::error::RuleViolation;
use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::layout::{TOLERANCE, children};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowHeight {
    pub list: String,
    pub min: u16,
    pub max: u16,
}

impl Check for RowHeight {
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        let rows = children(&got.geometry, &self.list)?;
        if rows.is_empty() {
            return Err(RuleViolation::new(format!(
                "layout: {:?} has no keyed rows",
                self.list
            )));
        }
        let (min, max) = (f32::from(self.min), f32::from(self.max));
        for row in rows {
            let h = row.rect[3];
            if h + TOLERANCE < min || h > max + TOLERANCE {
                return Err(RuleViolation::new(format!(
                    "layout: row {:?} of {:?} is {h} points tall, expected {min} to {max}",
                    row.chain.last().map_or("", String::as_str),
                    self.list
                )));
            }
        }
        Ok(())
    }
}
