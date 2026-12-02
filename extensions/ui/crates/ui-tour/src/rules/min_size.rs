//! On a touch size class every focus stop, or every one inside
//! `within`, is at least `min` points wide and tall (44 for a finger). A
//! pointer cell is skipped: the bar is for touch. A link set in running prose
//! is exempt.

use crate::error::RuleViolation;
use serde::{Deserialize, Serialize};

use super::Check;
use crate::capture::Capture;
use crate::cell::COMPACT;
use crate::drawn::ancestors;
use crate::layout::{TOLERANCE, inside};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MinSize {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
    pub min: u16,
}

// Why: a link set in running prose is as tall as its line; the touch minimum
// is for controls, not words. Rendered markdown is keyed `…-md`.
const PROSE: &[&str] = &["paragraph", "text", "article", "blockquote"];
const MARKDOWN_SUFFIX: &str = "-md";
const TEXT_FIELDS: &[&str] = &["textbox", "searchbox"];

fn inline_link(got: &Capture, stop: &[String]) -> bool {
    let Some(last) = stop.last() else {
        return false;
    };
    let in_markdown = stop.iter().any(|k| k.ends_with(MARKDOWN_SUFFIX));
    let all = &got.drawn;
    all.iter().enumerate().any(|(i, d)| {
        d.role == "link"
            && d.key.as_deref() == Some(last.as_str())
            && (in_markdown || ancestors(all, i).any(|(_, a)| PROSE.contains(&a.role.as_str())))
    })
}

fn text_field(got: &Capture, stop: &[String]) -> bool {
    let Some(last) = stop.last() else {
        return false;
    };
    got.drawn
        .iter()
        .any(|d| d.key.as_deref() == Some(last.as_str()) && TEXT_FIELDS.contains(&d.role.as_str()))
}

// Why: the native bar's Compact minimum (`native::metrics`) over every
// stop, but a link in prose and a text field, whose height follows what is
// typed (rune-kit's TextArea input, request R6).
pub(crate) fn touch_minimum(got: &Capture, min: f32) -> Result<(), RuleViolation> {
    touch_targets(got, None, min, |stop| {
        inline_link(got, stop) || text_field(got, stop)
    })
}

fn touch_targets(
    got: &Capture,
    within: Option<&str>,
    min: f32,
    skip: impl Fn(&[String]) -> bool,
) -> Result<(), RuleViolation> {
    let scope = inside(&got.geometry, within)?;
    for stop in got.stops.iter().filter(|s| !skip(s.as_slice())) {
        let Some(g) = scope.iter().find(|g| &g.chain == stop) else {
            continue;
        };
        let [_, _, w, h] = g.rect;
        if w + TOLERANCE < min || h + TOLERANCE < min {
            return Err(RuleViolation::new(format!(
                "layout: {:?} is {w} by {h} points on a touch size class, expected at least {min}",
                stop.join("/")
            )));
        }
    }
    Ok(())
}

impl Check for MinSize {
    fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        if got.viewport != COMPACT {
            return Ok(());
        }
        touch_targets(got, self.within.as_deref(), f32::from(self.min), |stop| {
            inline_link(got, stop)
        })
    }
}
