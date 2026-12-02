//! Focus left the opener during the script (into the
//! overlay it opened) and is back on it at the end.

use crate::error::RuleViolation;
use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FocusRestored {
    pub opener: String,
}

impl Check for FocusRestored {
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        let opener = self.opener.as_str();
        let left = got
            .history
            .iter()
            .any(|f| f.as_deref().is_some_and(|k| k != opener));
        if !left {
            return Err(RuleViolation::new(format!(
                "focus: never left {opener:?} during the script"
            )));
        }
        if got.focused.as_deref() != Some(opener) {
            return Err(RuleViolation::new(format!(
                "focus: on {:?} at the end, expected it back on {opener:?}",
                got.focused
            )));
        }
        Ok(())
    }
}
