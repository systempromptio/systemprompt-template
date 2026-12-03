//! What the phone holds for Scheduled besides the section: the client's
//! last snapshot, and each call sent to the client until the client reports
//! it done.

use systemprompt_identifiers::ScheduledJobId;
use systemprompt_mobile::{RunSchedulesSnapshot, ScheduleOutcome};

use crate::live::scheduled::Awaited;

#[derive(Debug, Clone)]
struct Waiting {
    awaited: Awaited,
    // Why: the client's last change as the call went out, and whether the
    // client has since shown the call in flight: the call is done once the
    // client lists it as idle and one of the two has moved.
    since: Option<ScheduleOutcome>,
    seen: bool,
}

/// What the phone holds for Scheduled besides the section: the client's
/// last snapshot and the calls it has not reported done.
#[derive(Debug, Clone, Default)]
pub struct ScheduledSource {
    pub(super) snapshot: Option<RunSchedulesSnapshot>,
    waiting: Vec<Waiting>,
}

const fn subject(awaited: &Awaited) -> Option<&ScheduledJobId> {
    match awaited {
        Awaited::Edit { id, .. }
        | Awaited::Update { id, .. }
        | Awaited::Open { id, .. }
        | Awaited::Run(id) => Some(id),
        Awaited::Save { .. } => None,
    }
}

// Why: an open that went through moves no change; the client holding the
// schedule opened is its report.
fn opened(awaited: &Awaited, snapshot: &RunSchedulesSnapshot) -> bool {
    let Awaited::Open { id, .. } = awaited else {
        return false;
    };
    snapshot
        .opened
        .as_ref()
        .is_some_and(|detail| &detail.summary.id == id)
}

impl ScheduledSource {
    pub(super) fn wait(&mut self, awaited: Awaited) {
        self.waiting.push(Waiting {
            awaited,
            since: self.snapshot.as_ref().and_then(|s| s.last_change.clone()),
            seen: false,
        });
    }

    // Why: the calls this snapshot reports done, taken off the list.
    pub(super) fn settle(&mut self, snapshot: &RunSchedulesSnapshot) -> Vec<Awaited> {
        let mut done = Vec::new();
        self.waiting.retain_mut(|waiting| {
            let subject = subject(&waiting.awaited);
            if snapshot.changing.iter().any(|id| id.as_ref() == subject) {
                waiting.seen = true;
                return true;
            }
            if !(waiting.seen
                || opened(&waiting.awaited, snapshot)
                || snapshot.last_change != waiting.since)
            {
                return true;
            }
            done.push(waiting.awaited.clone());
            false
        });
        done
    }
}
