//! N1, Fluent motion only: a shared-element flight only as a connected
//! animation (onto an element keyed `session:...` or `instance:...`), a
//! stagger only within
//! Fluent's bound (at most 8 rows 20 ms apart), every timed entrance and
//! exit on one of the theme's motion tokens (`fast`, `normal`, `slow`,
//! `emphasis`; the `layout` spring moves a box and is not timed), and no
//! rolling figure; under reduced motion no flight, no stagger and nothing
//! timed at all. Rune keeps neither the matched id nor the
//! enter delay on an element, so these are read from the frames
//! (`witness`); a rolling figure is a clipped `text` element drawn from two
//! or more glyph texts that spell its label, which is how rune-kit's
//! `RollingText` is built.

use crate::capture::Capture;
use crate::drawn::{Drawn, name};
use crate::error::RuleViolation;

fn glyphs(all: &[Drawn], i: usize) -> Vec<&str> {
    all.iter()
        .enumerate()
        .filter(|&(j, _)| crate::drawn::within(all, j, i))
        .filter_map(|(_, d)| d.text.as_deref())
        .collect()
}

pub(super) fn rolling(all: &[Drawn]) -> Option<&Drawn> {
    all.iter().enumerate().find_map(|(i, d)| {
        let label = d.text.as_deref()?;
        if d.role != "text" || !d.clips {
            return None;
        }
        let parts = glyphs(all, i);
        (parts.len() >= 2 && parts.concat() == label).then_some(d)
    })
}

pub(super) fn check(got: &Capture) -> Result<(), RuleViolation> {
    let w = &got.witness;
    if let Some(flight) = w.matched.first() {
        return Err(RuleViolation::new(format!(
            "a shared-element flight from {flight} that is not a connected animation"
        )));
    }
    if let Some(stagger) = w.staggered.first() {
        return Err(RuleViolation::new(format!(
            "a stagger past Fluent's bound: {stagger}"
        )));
    }
    if let Some(off) = w.off_token.first() {
        return Err(RuleViolation::new(format!(
            "a duration outside the motion tokens: {off}"
        )));
    }
    if w.reduced {
        if let Some(flight) = w.connected.first() {
            return Err(RuleViolation::new(format!(
                "a connected flight from {flight} under reduced motion"
            )));
        }
        if let Some(stagger) = w.staggers.first() {
            return Err(RuleViolation::new(format!(
                "a stagger under reduced motion: {stagger}"
            )));
        }
        if let Some(timed) = w.timed.first() {
            return Err(RuleViolation::new(format!(
                "{timed} under reduced motion; it lands at once"
            )));
        }
    }
    if let Some(d) = rolling(&got.drawn) {
        return Err(RuleViolation::new(format!(
            "{:?} is a rolling figure",
            name(d)
        )));
    }
    Ok(())
}
