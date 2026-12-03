//! How many columns a card grid takes.
//!
//! As many as fit at the minimum column width with the gap between them, at
//! least one, and the width each gets. The width is the grid's container's when
//! the grid is measured.

mod strings;
mod view;

pub use view::{CardGrid, GridCard};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

#[must_use]
pub fn columns(width: f32, min: f32, gap: f32) -> (usize, f32) {
    let fit = ((width + gap) / (min + gap)).floor();
    let count = if fit.is_finite() && fit >= 1.0 {
        fit as usize
    } else {
        1
    };
    let gaps = gap * (count as f32 - 1.0);
    (count, ((width - gaps) / count as f32).max(0.0))
}

// Why: where a held card lands after a drag of `travel` points over cells
// `pitch` apart, in a grid of `count` columns, clamped to the first and
// last card.
#[must_use]
pub fn landing(
    from: usize,
    travel: (f32, f32),
    pitch: (f32, f32),
    count: usize,
    len: usize,
) -> usize {
    let steps = |t: f32, p: f32| {
        if p > 0.0 && t.is_finite() {
            (t / p).round()
        } else {
            0.0
        }
    };
    let moved = steps(travel.1, pitch.1).mul_add(count as f32, steps(travel.0, pitch.0));
    let last = len.saturating_sub(1) as f32;
    (from as f32 + moved).clamp(0.0, last) as usize
}

// Why: Alt with an arrow in a grid: one card along a line, a whole line
// up or down; none past the first or last card.
#[must_use]
pub const fn neighbour(index: usize, delta: isize, len: usize) -> Option<usize> {
    let to = index as isize + delta;
    if to < 0 || to as usize >= len || delta == 0 {
        None
    } else {
        Some(to as usize)
    }
}
