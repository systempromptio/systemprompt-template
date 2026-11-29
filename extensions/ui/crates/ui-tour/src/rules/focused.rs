//! `focused`: once the subject's script has run, focus is on the node.

use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Focused {
    pub node: String,
}

impl Check for Focused {
    fn check(&self, got: &Capture) -> Result<(), String> {
        if got.focused.as_deref() == Some(self.node.as_str()) {
            return Ok(());
        }
        Err(format!(
            "focus: on {:?}, expected {:?}",
            got.focused, self.node
        ))
    }
}
