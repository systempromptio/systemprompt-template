//! Once the subject's script has run, focus is on the node.

use crate::error::RuleViolation;
use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Focused {
    pub node: String,
}

impl Check for Focused {
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        if got.focused.as_deref() == Some(self.node.as_str()) {
            return Ok(());
        }
        Err(RuleViolation::new(format!(
            "focus: on {:?}, expected {:?}",
            got.focused, self.node
        )))
    }
}
