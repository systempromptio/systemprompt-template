//! Whether this frame reduces motion, set by the host before it builds the
//! view (`Cx::is_reduced_motion`), as it sets the environment. Rune lands
//! travel at once under reduced motion but still fades opacity on the
//! motion an element names, so the kit's helpers read this and land what
//! they hold at once instead (native bar N1: under reduced motion nothing
//! is timed).

use std::cell::Cell;

thread_local! {
    static REDUCED: Cell<bool> = const { Cell::new(false) };
}

/// Sets whether this frame reduces motion; the host calls it before the view.
pub fn set_reduced(on: bool) {
    REDUCED.with(|r| r.set(on));
}

/// Whether this frame reduces motion.
#[must_use]
pub fn reduced() -> bool {
    REDUCED.with(Cell::get)
}
