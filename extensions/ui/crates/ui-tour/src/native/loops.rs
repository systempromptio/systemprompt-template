//! Section 4's one running indicator: while anything in the view is busy,
//! exactly one element's own loop is cycling on the last frame; when
//! nothing is busy none is, and under reduced motion none is either. A loop
//! is read from the frames (`witness`), since a loop at rest keeps a phase.

use crate::capture::Capture;

pub(super) fn check(got: &Capture) -> Result<(), String> {
    let loops = &got.witness.looping;
    if got.witness.reduced {
        return match loops.first() {
            Some(l) => Err(format!("{l:?} loops under reduced motion")),
            None => Ok(()),
        };
    }
    let Some(busy) = got.busy.iter().next() else {
        return match loops.first() {
            Some(l) => Err(format!("{l:?} loops while nothing is busy")),
            None => Ok(()),
        };
    };
    match loops.as_slice() {
        [_] => Ok(()),
        [] => Err(format!(
            "{busy:?} is busy and nothing moves; one running indicator loops"
        )),
        many => Err(format!(
            "{} elements loop while busy ({}); only one running indicator moves",
            many.len(),
            many.join(", ")
        )),
    }
}
