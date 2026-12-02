//! The native bar's machine checks (05-native-feel section 6.4), run on every
//! capture of every cell, not written per expectation: a state that fails one
//! fails the tour and cannot be listed as known.
//!
//! N1 Fluent motion on the token set (`still`), one running indicator while
//! busy (`loops`) and the signature moments only where the environment and
//! section 4.2 allow them (`signature`); N3 chrome recedes (`chrome`); N4 a
//! reading measure (`measure`, NF-40); N5 the window is the surface and buttons
//! are fills (`surface`); N8 popups and rows behave (`popups`); N6 the
//! platform's interface face draws and the brand face only the wordmark
//! (`fonts`); N9 a tool's density by size class (`metrics`).

use crate::capture::Capture;
use crate::error::RuleViolation;

mod chrome;
mod fonts;
mod loops;
mod measure;
mod metrics;
mod popups;
mod signature;
mod still;
mod surface;

// Why: layout rounds to device pixels at scale 2, as the layout rules
// allow.
pub(crate) const TOLERANCE: f32 = crate::layout::TOLERANCE;

// Why: the first failure is reported, in the order the bar lists them.
pub fn check(got: &Capture) -> Result<(), RuleViolation> {
    still::check(got).map_err(under("N1"))?;
    loops::check(got).map_err(under("N1"))?;
    signature::check(got).map_err(under("N1"))?;
    chrome::check(got).map_err(under("N3"))?;
    measure::check(got).map_err(under("N4"))?;
    surface::check(got).map_err(under("N5"))?;
    popups::check(got).map_err(under("N8"))?;
    fonts::check(got).map_err(under("N6"))?;
    metrics::check(got).map_err(under("N9"))
}

// Why: each failure is named by the bar it breaks, so the tour reads which.
fn under(bar: &'static str) -> impl Fn(RuleViolation) -> RuleViolation {
    move |cause| cause.under(bar)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_fluent;
#[cfg(test)]
mod tests_loops;
#[cfg(test)]
mod tests_surface;
