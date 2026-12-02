//! A view has at most one element filled with the accent
//! colour, so its primary action is never in doubt.

use crate::error::RuleViolation;
use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Copy)]
#[serde(deny_unknown_fields)]
pub struct OnePrimary;

impl Check for OnePrimary {
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        let filled: Vec<String> = got
            .geometry
            .iter()
            .filter(|g| g.accent)
            .map(|g| g.chain.join("/"))
            .collect();
        if filled.len() > 1 {
            return Err(RuleViolation::new(format!(
                "layout: {} elements are accent filled ({}), expected one primary at most",
                filled.len(),
                filled.join(", ")
            )));
        }
        Ok(())
    }
}
