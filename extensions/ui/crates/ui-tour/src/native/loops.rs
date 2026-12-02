//! Section 4's one running indicator: while a run is in flight (the
//! session header draws its `run` dot or its shimmer, or the composer
//! offers Stop) exactly one element's own loop is cycling on the last frame,
//! and the session header holds exactly one of the shimmer and the run dot
//! (NF-43): the shimmer where effects run, the dot where they do not; with no
//! run none is but the ambient wash of the splash and the empty session page,
//! and under reduced motion none is either. A loading placeholder
//! is busy but still by design (N1), so busy alone asks for no loop. A loop
//! is read from the frames (`witness`), since a loop at rest keeps a phase.

use crate::error::RuleViolation;
use std::collections::BTreeSet;

// Why: the one ambient loop the bar allows (section 4), on the signed-out
// splash and the empty session page; never while a run is in flight. Where
// the signature moments run, the running indicator is the thinking shimmer
// (S1), an effect slot the compositor animates rather than an element's own
// loop. Where each may be drawn is `signature`'s.
use super::signature::{AMBIENT, SHIMMER};
use crate::capture::Capture;
use crate::drawn::{Drawn, ancestors};

const HEADER: &str = "session-header";
const RUN_DOT: &str = "run";
// Why: the composer's send button reads Stop while a reply streams and
// Stopping while it ends (ui-views composer/strings.rs).
const STOP_LABELS: &[&str] = &["Stop", "Stopping"];

fn keyed(d: &Drawn, key: &str) -> bool {
    d.key.as_deref() == Some(key)
}

fn in_header(all: &[Drawn], key: &str) -> bool {
    all.iter()
        .enumerate()
        .any(|(i, d)| keyed(d, key) && ancestors(all, i).any(|(_, a)| keyed(a, HEADER)))
}

pub(super) fn run_in_flight(all: &[Drawn]) -> bool {
    if in_header(all, RUN_DOT) || in_header(all, SHIMMER) {
        return true;
    }
    all.iter().enumerate().any(|(i, d)| {
        d.text
            .as_deref()
            .is_some_and(|t| STOP_LABELS.contains(&t.trim()))
            && ancestors(all, i).any(|(_, a)| a.role == "button")
    })
}

// Why: NF-43, one running indicator in the header: the shimmer replaces
// the dot where effects run, and the dot stands where they do not.
pub(super) fn indicator(got: &Capture) -> Result<(), RuleViolation> {
    let all = &got.drawn;
    let header = all.iter().any(|d| keyed(d, HEADER));
    if !header || !run_in_flight(all) {
        return Ok(());
    }
    let effects = got.witness.effects && !got.witness.reduced;
    let wrong = match (in_header(all, SHIMMER), in_header(all, RUN_DOT)) {
        (true, true) => Some("draws the shimmer and the run dot; one indicator runs"),
        (false, false) => Some("shows no indicator while a run is in flight"),
        (true, false) if !effects => Some("shimmers with effects off, where the dot stands"),
        (false, true) if effects => Some("draws the run dot where the shimmer runs"),
        _ => None,
    };
    wrong.map_or(Ok(()), |why| {
        Err(RuleViolation::new(format!("the session header {why}")))
    })
}

// Why: the ambient moment may be several loops under its one key (the
// Surfaces figure's eight travelling marks, keyed `ambient-wash-request-*`
// and `ambient-wash-decision-*` under the figure keyed `ambient-wash`).
// A loop belongs to the moment whose path segment is the key itself, and
// that moment is its path up to that segment, so two washes are two moments
// and a mark that only borrows the key's spelling is none.
fn moment(path: &str) -> Option<&str> {
    let mut end = 0;
    for segment in path.split('/') {
        end += segment.len();
        if segment == AMBIENT {
            return Some(&path[..end]);
        }
        end += 1;
    }
    None
}

pub(super) fn check(got: &Capture) -> Result<(), RuleViolation> {
    indicator(got)?;
    let loops = &got.witness.looping;
    if got.witness.reduced {
        return loops.first().map_or(Ok(()), |l| {
            Err(RuleViolation::new(format!(
                "{l:?} loops under reduced motion"
            )))
        });
    }
    if !run_in_flight(&got.drawn) {
        let other: Vec<&String> = loops.iter().filter(|l| moment(l).is_none()).collect();
        let washes: BTreeSet<&str> = loops.iter().filter_map(|l| moment(l)).collect();
        if washes.len() > 1 {
            return Err(RuleViolation::new("more than one ambient wash loops"));
        }
        return other.first().map_or(Ok(()), |l| {
            Err(RuleViolation::new(format!(
                "{l:?} loops while no run is in flight"
            )))
        });
    }
    let shimmers = got.drawn.iter().filter(|d| keyed(d, SHIMMER)).count();
    match (loops.as_slice(), shimmers) {
        ([], 1) | ([_], 0) => Ok(()),
        (_, n) if n > 1 => Err(RuleViolation::new(format!(
            "{n} shimmers run at once; one running indicator moves"
        ))),
        ([_, ..], 1) => Err(RuleViolation::new(format!(
            "{} loops beside the shimmer; only one running indicator moves",
            loops.join(", ")
        ))),
        ([], _) => Err(RuleViolation::new(
            "a run is in flight and nothing moves; one running indicator loops",
        )),
        (many, _) => Err(RuleViolation::new(format!(
            "{} elements loop while a run is in flight ({}); only one running indicator moves",
            many.len(),
            many.join(", ")
        ))),
    }
}
