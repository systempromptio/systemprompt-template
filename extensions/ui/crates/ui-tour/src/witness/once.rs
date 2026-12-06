//! A one-shot: a sequence that plays once and rests at its end (the
//! splash's mark build). Rune's element info carries a loop's phase but not
//! whether it repeats, so it is read from the frames: a finite sequence's
//! phase only rises, from nothing to one, and rests there; a repeating loop
//! wraps back. A phase that moved on the last frame, never fell and has not
//! reached its end is a one-shot still playing, which the tour settles out
//! rather than reading as a loop left running.

use super::Watch;

// Why: a finite track's phase is clamped to one at its end.
const END: f64 = 1.0;

pub(super) fn under_way(w: &Watch) -> bool {
    w.cycled.iter().any(|(path, &at)| {
        at == w.frame && !w.wrapped.contains(path) && w.phase.get(path).is_some_and(|&p| p < END)
    })
}

// Why: a one-shot whose last step lands it on its end has finished, though
// its phase moved on that frame; it rests there from then on.
pub(super) fn played_out(w: &Watch, path: &str) -> bool {
    !w.wrapped.contains(path) && w.phase.get(path).is_some_and(|&p| p >= END)
}

#[cfg(test)]
#[path = "once_tests.rs"]
mod tests;
