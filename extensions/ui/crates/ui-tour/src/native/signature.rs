//! Section 4.2's signature moments, a closed list, read by their keys:
//! the thinking shimmer (`shimmer`), the ambient moment (`ambient-wash`:
//! on the splash the Surfaces figure, whose travelling marks loop beneath
//! it), the arrival glow (`arrival-glow`) and the drop target
//! (`drop-glow`). With effects off (the headless default, standing for the
//! CPU renderer and reduced transparency) or under reduced motion nothing
//! of them loops and none is drawn but the ambient moment's still figure,
//! and that only where its wash may lie. With effects on each appears only
//! where 4.2 lists it: one shimmer, only while a run is in flight; the wash
//! only on the empty session page and the signed-out splash, and not while
//! a run is in flight; the arrival glow only on a permission request, and no
//! longer moving once the capture has settled (it glows once, over `emphasis`);
//! the drop glow only on the composer, which draws it only while files
//! are dragged over the window.

use super::loops::run_in_flight;
use crate::capture::Capture;
use crate::drawn::{Drawn, ancestors};
use crate::error::RuleViolation;

pub(super) const SHIMMER: &str = "shimmer";
pub(super) const AMBIENT: &str = "ambient-wash";
pub(super) const ARRIVAL: &str = "arrival-glow";
pub(super) const DROP: &str = "drop-glow";
const MOMENTS: [&str; 4] = [SHIMMER, AMBIENT, ARRIVAL, DROP];
// Why: the pages the wash may lie on: the empty session page (ui-views
// composer/empty.rs) and the signed-out splash, whose every part is keyed
// `signin...` (ui-views signin).
const WASH_PAGES: &[&str] = &["empty-session", "signin"];
// Why: a permission request is drawn in the composer's place by the dock's
// frame, keyed `dock-frame` (ui-components dock_frame), whose surface
// carries the glow beside the held request, or by the transcript's
// approval, whose parts are keyed `approval...`.
const REQUESTS: &[&str] = &["dock-frame", "approval"];
// Why: every part of the composer is keyed `composer...`.
const COMPOSER: &str = "composer";

fn under(all: &[Drawn], i: usize, prefixes: &[&str]) -> bool {
    ancestors(all, i).any(|(_, a)| {
        a.key
            .as_deref()
            .is_some_and(|k| prefixes.iter().any(|p| k.starts_with(p)))
    })
}

fn present(all: &[Drawn]) -> Vec<(usize, &'static str)> {
    all.iter()
        .enumerate()
        .filter_map(|(i, d)| {
            let key = d.key.as_deref()?;
            MOMENTS.iter().find(|m| **m == key).map(|m| (i, *m))
        })
        .collect()
}

// Why: the frames name a loop by its path, which carries the keys above it.
fn moving<'a>(got: &'a Capture, moment: &str) -> Option<&'a String> {
    got.witness.looping.iter().find(|l| l.contains(moment))
}

fn off(got: &Capture) -> Result<(), RuleViolation> {
    let why = if got.witness.reduced {
        "under reduced motion"
    } else {
        "with effects off"
    };
    let all = &got.drawn;
    for (i, m) in present(all) {
        // Why: the Surfaces figure stands still where its marks may not
        // travel, so the moment's key is drawn; nothing under it moves.
        if m == AMBIENT && under(all, i, WASH_PAGES) {
            continue;
        }
        return Err(RuleViolation::new(format!(
            "the signature moment {m:?} is drawn {why}"
        )));
    }
    MOMENTS
        .iter()
        .find_map(|m| moving(got, m))
        .map_or(Ok(()), |l| {
            Err(RuleViolation::new(format!("{l:?} loops {why}")))
        })
}

fn placed(all: &[Drawn], i: usize, moment: &str, busy: bool) -> Result<(), RuleViolation> {
    let wrong = match moment {
        SHIMMER if !busy => Some("while no run is in flight"),
        AMBIENT if busy => Some("while a run is in flight"),
        AMBIENT if !under(all, i, WASH_PAGES) => Some("off the empty session page and the splash"),
        ARRIVAL if !under(all, i, REQUESTS) => Some("off a permission request"),
        DROP if !under(all, i, &[COMPOSER]) => Some("off the composer"),
        _ => None,
    };
    wrong.map_or(Ok(()), |why| {
        Err(RuleViolation::new(format!(
            "the signature moment {moment:?} is drawn {why}"
        )))
    })
}

pub(super) fn check(got: &Capture) -> Result<(), RuleViolation> {
    if !got.witness.effects || got.witness.reduced {
        return off(got);
    }
    let all = &got.drawn;
    let busy = run_in_flight(all);
    let found = present(all);
    let shimmers = found.iter().filter(|(_, m)| *m == SHIMMER).count();
    if shimmers > 1 {
        return Err(RuleViolation::new(format!(
            "{shimmers} shimmers are drawn; one runs per view"
        )));
    }
    for (i, moment) in found {
        placed(all, i, moment, busy)?;
    }
    moving(got, ARRIVAL).map_or(Ok(()), |l| {
        Err(RuleViolation::new(format!(
            "{l:?} still glows after `emphasis`; it glows once"
        )))
    })
}
