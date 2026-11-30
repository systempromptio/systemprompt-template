//! `min_size`: on a touch size class every focus stop, or every one inside
//! `within`, is at least `min` points wide and tall (44 for a finger). A
//! pointer cell is skipped: the bar is for touch. The native metrics rule
//! (`native::metrics`) holds every capture to the same check at 44.

use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::cell::COMPACT;
use crate::layout::{TOLERANCE, inside};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MinSize {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
    pub min: u16,
}

/// Every focus stop inside `within` is at least `min` points each way,
/// whatever the size class.
pub(crate) fn touch_targets(got: &Capture, within: Option<&str>, min: f32) -> Result<(), String> {
    let scope = inside(&got.geometry, within)?;
    for stop in &got.stops {
        let Some(g) = scope.iter().find(|g| &g.chain == stop) else {
            continue;
        };
        let [_, _, w, h] = g.rect;
        if w + TOLERANCE < min || h + TOLERANCE < min {
            return Err(format!(
                "layout: {:?} is {w} by {h} points on a touch size class, expected at least {min}",
                stop.join("/")
            ));
        }
    }
    Ok(())
}

impl Check for MinSize {
    fn check(&self, got: &Capture) -> Result<(), String> {
        if got.viewport != COMPACT {
            return Ok(());
        }
        touch_targets(got, self.within.as_deref(), f32::from(self.min))
    }
}
