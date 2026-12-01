//! Section 4's one running indicator: while a run is in flight (the
//! session header draws its `run` dot, or the composer offers Stop)
//! exactly one element's own loop is cycling on the last frame; with no run
//! none is but the ambient wash of the splash and the empty session page,
//! and under reduced motion none is either. A loading placeholder
//! is busy but still by design (N1), so busy alone asks for no loop. A loop
//! is read from the frames (`witness`), since a loop at rest keeps a phase.

use crate::capture::Capture;
use crate::drawn::{Drawn, ancestors};

const HEADER: &str = "session-header";
// Why: the one ambient loop the bar allows (section 4), on the signed-out
// splash and the empty session page; never while a run is in flight.
const AMBIENT: &str = "ambient-wash";
const RUN_DOT: &str = "run";
// Why: where the signature moments run, the running indicator is the
// thinking shimmer (S1), an effect slot the compositor animates rather than
// an element's own loop.
const SHIMMER: &str = "shimmer";
// Why: the composer's send button reads Stop while a reply streams and
// Stopping while it ends (ui-views composer/strings.rs).
const STOP_LABELS: &[&str] = &["Stop", "Stopping"];

fn keyed(d: &Drawn, key: &str) -> bool {
    d.key.as_deref() == Some(key)
}

pub(super) fn run_in_flight(all: &[Drawn]) -> bool {
    all.iter().enumerate().any(|(i, d)| {
        let dot = keyed(d, RUN_DOT) && ancestors(all, i).any(|(_, a)| keyed(a, HEADER));
        let stop = d
            .text
            .as_deref()
            .is_some_and(|t| STOP_LABELS.contains(&t.trim()))
            && ancestors(all, i).any(|(_, a)| a.role == "button");
        dot || stop
    })
}

pub(super) fn check(got: &Capture) -> Result<(), String> {
    let loops = &got.witness.looping;
    if got.witness.reduced {
        return match loops.first() {
            Some(l) => Err(format!("{l:?} loops under reduced motion")),
            None => Ok(()),
        };
    }
    let ambient = |l: &String| l.contains(AMBIENT);
    if !run_in_flight(&got.drawn) {
        let other: Vec<&String> = loops.iter().filter(|l| !ambient(l)).collect();
        if loops.len() - other.len() > 1 {
            return Err("more than one ambient wash loops".to_owned());
        }
        return match other.first() {
            Some(l) => Err(format!("{l:?} loops while no run is in flight")),
            None => Ok(()),
        };
    }
    let shimmers = got.drawn.iter().filter(|d| keyed(d, SHIMMER)).count();
    match (loops.as_slice(), shimmers) {
        ([], 1) | ([_], 0) => Ok(()),
        (_, n) if n > 1 => Err(format!(
            "{n} shimmers run at once; one running indicator moves"
        )),
        ([_, ..], 1) => Err(format!(
            "{} loops beside the shimmer; only one running indicator moves",
            loops.join(", ")
        )),
        ([], _) => {
            Err("a run is in flight and nothing moves; one running indicator loops".to_owned())
        },
        (many, _) => Err(format!(
            "{} elements loop while a run is in flight ({}); only one running indicator moves",
            many.len(),
            many.join(", ")
        )),
    }
}
