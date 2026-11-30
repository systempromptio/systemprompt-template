//! The native bar's machine checks (05-native-feel section 6.4), run on
//! every capture of every cell, not written per expectation: a state that
//! fails one fails the tour and cannot be listed as known. N1 still by
//! default (`still`) with one running indicator while busy (`loops`), N3
//! chrome recedes (`chrome`), N5 the window is the surface and buttons are
//! fills (`surface`), N8 popups and rows behave (`popups`), N6 the
//! platform's interface face draws and the brand face only the wordmark
//! (`fonts`), N9 a tool's density by size class
//! (`metrics`).

use crate::capture::Capture;

mod chrome;
mod fonts;
mod loops;
mod metrics;
mod popups;
mod still;
mod surface;

// Why: layout rounds to device pixels at scale 2, as the layout rules
// allow.
pub(crate) const TOLERANCE: f32 = crate::layout::TOLERANCE;

// Why: the first failure is reported, in the order the bar lists them.
pub fn check(got: &Capture) -> Result<(), String> {
    still::check(got).map_err(|e| format!("N1: {e}"))?;
    loops::check(got).map_err(|e| format!("N1: {e}"))?;
    chrome::check(got).map_err(|e| format!("N3: {e}"))?;
    surface::check(got).map_err(|e| format!("N5: {e}"))?;
    popups::check(got).map_err(|e| format!("N8: {e}"))?;
    fonts::check(got).map_err(|e| format!("N6: {e}"))?;
    metrics::check(got).map_err(|e| format!("N9: {e}"))
}

#[cfg(test)]
mod tests;
