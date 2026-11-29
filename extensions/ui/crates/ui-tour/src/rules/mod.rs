//! The rules an expectation keeps beside its tree, written by hand: where
//! parts are drawn and where focus is. The tree alone cannot show these, and
//! each was a defect once. One enum names every kind, so an expectation is
//! read in one place; each kind's check is its own module, so a new kind is
//! one variant and one module.

use serde::{Deserialize, Serialize};

use crate::capture::Capture;

mod aligned_start;
mod below;
mod focus_restored;
mod focus_trapped;
mod focused;
mod in_viewport;
mod inset;
mod larger_text;

pub use aligned_start::AlignedStart;
pub use below::Below;
pub use focus_restored::FocusRestored;
pub use focus_trapped::FocusTrapped;
pub use focused::Focused;
pub use in_viewport::InViewport;
pub use inset::Inset;
pub use larger_text::LargerText;

/// What one rule kind checks against a capture.
pub trait Check {
    fn check(&self, got: &Capture) -> Result<(), String>;
}

/// One rule, tagged by its kind in the JSON (`"rule": "below"`). Layout:
/// `aligned_start`, `below`, `inset`, `in_viewport`, `larger_text`. Focus:
/// `focused`, `focus_trapped`, `focus_restored`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum Rule {
    AlignedStart(AlignedStart),
    Below(Below),
    Inset(Inset),
    InViewport(InViewport),
    LargerText(LargerText),
    Focused(Focused),
    FocusTrapped(FocusTrapped),
    FocusRestored(FocusRestored),
}

impl Rule {
    pub fn check(&self, got: &Capture) -> Result<(), String> {
        match self {
            Self::AlignedStart(r) => r.check(got),
            Self::Below(r) => r.check(got),
            Self::Inset(r) => r.check(got),
            Self::InViewport(r) => r.check(got),
            Self::LargerText(r) => r.check(got),
            Self::Focused(r) => r.check(got),
            Self::FocusTrapped(r) => r.check(got),
            Self::FocusRestored(r) => r.check(got),
        }
    }
}

#[cfg(test)]
mod tests;
