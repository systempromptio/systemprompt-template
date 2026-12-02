//! Nothing, or nothing inside `within`, scrolls sideways,
//! reaches past the viewport's side edges, or is cut across its width by an
//! ancestor's clip. Clipping top and bottom is a vertical scroll's job and
//! passes.

use crate::error::RuleViolation;
use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::layout::{TOLERANCE, inside};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoOverflow {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
}

impl Check for NoOverflow {
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        let width = got.viewport.0;
        for g in inside(&got.geometry, self.within.as_deref())? {
            let name = g.chain.join("/");
            let [x, _, w, _] = g.rect;
            if g.scrolls_x {
                return Err(RuleViolation::new(format!(
                    "layout: {name:?} scrolls sideways"
                )));
            }
            if x + TOLERANCE < 0.0 || x + w > width + TOLERANCE {
                return Err(RuleViolation::new(format!(
                    "layout: {name:?} spans {x} to {}, past the {width} point viewport",
                    x + w
                )));
            }
            let shown = g.visible[3] > 0.0;
            if shown && g.visible[2] + TOLERANCE < w {
                return Err(RuleViolation::new(format!(
                    "layout: {name:?} is clipped to {} of its {w} points across",
                    g.visible[2]
                )));
            }
        }
        Ok(())
    }
}
