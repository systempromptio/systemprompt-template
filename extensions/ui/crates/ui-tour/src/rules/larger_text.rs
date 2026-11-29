//! `larger_text`: the node is set in a larger type than `than`.

use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::layout::size;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LargerText {
    pub node: String,
    pub than: String,
}

impl Check for LargerText {
    fn check(&self, got: &Capture) -> Result<(), String> {
        let (node, than) = (&self.node, &self.than);
        let (a, b) = (size(&got.geometry, node)?, size(&got.geometry, than)?);
        if a > b {
            return Ok(());
        }
        Err(format!(
            "layout: {node:?} is set at {a}, not larger than {than:?} at {b}"
        ))
    }
}
