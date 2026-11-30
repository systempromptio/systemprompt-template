//! N1, still by default: no shared-element flight (an `El::matched`
//! handover on any frame that reached the state), no stagger (siblings
//! mounted together that finish entering apart) and no rolling figure.
//! Rune keeps neither the matched id nor the enter delay on an element, so
//! the first two are read from the frames (`witness`); a rolling figure is
//! a clipped `text` element drawn from two or more glyph texts that spell
//! its label, which is how rune-kit's `RollingText` is built.

use crate::capture::Capture;
use crate::drawn::{Drawn, name};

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

pub(super) fn check(got: &Capture) -> Result<(), String> {
    if let Some(flight) = got.witness.matched.first() {
        return Err(format!("a shared-element flight from {flight}"));
    }
    if let Some(stagger) = got.witness.staggered.first() {
        return Err(format!("a staggered entrance: {stagger}"));
    }
    if let Some(d) = rolling(&got.drawn) {
        return Err(format!("{:?} is a rolling figure", name(d)));
    }
    Ok(())
}
