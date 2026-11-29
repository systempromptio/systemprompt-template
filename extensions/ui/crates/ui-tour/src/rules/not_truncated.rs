//! `not_truncated`: no text, or none inside `within`, was cut or faded by
//! truncation on the captured frame.

use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::layout::inside;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotTruncated {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
}

impl Check for NotTruncated {
    fn check(&self, got: &Capture) -> Result<(), String> {
        match inside(&got.geometry, self.within.as_deref())?
            .iter()
            .find(|g| g.text_cut)
        {
            Some(g) => Err(format!(
                "layout: the text of {:?} is truncated",
                g.chain.join("/")
            )),
            None => Ok(()),
        }
    }
}
