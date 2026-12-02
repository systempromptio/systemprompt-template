//! Tab cycles inside `within` (a modal) and never leaves it.

use crate::error::RuleViolation;
use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FocusTrapped {
    pub within: String,
}

impl Check for FocusTrapped {
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        let within = &self.within;
        if got.stops.is_empty() {
            return Err(RuleViolation::new(format!(
                "focus: no Tab stop, expected a cycle inside {within:?}"
            )));
        }
        if let Some((i, _)) = got
            .stops
            .iter()
            .enumerate()
            .find(|(_, chain)| !chain.contains(within))
        {
            return Err(RuleViolation::new(format!(
                "focus: Tab stop {:?} is outside {within:?}",
                got.focus[i]
            )));
        }
        if !got.cycled {
            return Err(RuleViolation::new(format!(
                "focus: Tab never came back round inside {within:?}"
            )));
        }
        Ok(())
    }
}
