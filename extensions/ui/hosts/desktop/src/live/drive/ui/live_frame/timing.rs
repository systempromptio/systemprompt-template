//! The frame's calls in flight: each one still running is said to be alive
//! every heartbeat, and one past the page's budget is answered as failed and
//! its late answer dropped (dynapps `router.js`).

use super::LiveDesk;
use super::router::{self, BUDGET_MS, TIMEOUT};

// Why: seconds between two heartbeats of one call.
pub(crate) const HEARTBEAT: f64 = 30.0;

/// One call the frame waits on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InFlight {
    pub id: u64,
    pub started: f64,
    pub beat: f64,
    pub beats: u32,
}

const fn budget() -> f64 {
    BUDGET_MS as f64 / 1000.0
}

pub(crate) fn started(d: &mut LiveDesk, id: u64) {
    d.flight.push(InFlight {
        id,
        started: d.now,
        beat: d.now,
        beats: 0,
    });
}

#[must_use]
pub(crate) fn settled(d: &mut LiveDesk, id: u64) -> bool {
    let before = d.flight.len();
    d.flight.retain(|f| f.id != id);
    before != d.flight.len()
}

pub(crate) fn tick(d: &mut LiveDesk, now: f64) {
    d.now = now;
    let mut said = Vec::new();
    d.flight.retain_mut(|f| {
        if now - f.started >= budget() {
            said.push(router::refuse(
                f.id,
                TIMEOUT,
                "the call ran past the page's budget",
            ));
            return false;
        }
        if now - f.beat >= HEARTBEAT {
            f.beat = now;
            f.beats += 1;
            said.push(router::progress(f.id, f.beats));
        }
        true
    });
    d.outbox.extend(said);
}
