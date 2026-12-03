//! The client's schedules as the Scheduled section reads them: each
//! schedule as a routine's row and its facts, the read a snapshot answers,
//! and what the client's last change came to as the answer the section is
//! waiting for.
//!
//! A schedule runs on the instance, in UTC, for the person signed in, so
//! every row is theirs and in the cloud. The scheduler's cron dialect may
//! lead with a seconds field; the section reads five fields, so a leading
//! zero of six is dropped.

use chrono::{DateTime, Utc};
use systemprompt_mobile::{FeatureFault, FeaturePhase, RunSchedulesSnapshot, ScheduleOutcome};
use systemprompt_models::sessions::{SchedulePauseReason, ScheduleState, ScheduleSummary};
use systemprompt_ui_components::locale::Elapsed;
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::model::{
    CronSchedule, LastRun, RoutinePlace, RoutineRow, RoutineState, Until,
};
use systemprompt_ui_sections::scheduled::{
    Asked, InstanceFault, RoutineFacts, ScheduledAnswer, ScheduledProblem,
};

use crate::live::scheduled::{Awaited, ZONE, job_id, row_ref};

#[must_use]
pub fn five_fields(cron: &str) -> String {
    let fields: Vec<&str> = cron.split_whitespace().collect();
    match fields.as_slice() {
        ["0", rest @ ..] if rest.len() == 5 => rest.join(" "),
        _ => fields.join(" "),
    }
}

const fn state(state: ScheduleState) -> RoutineState {
    match state {
        ScheduleState::Active => RoutineState::Active,
        ScheduleState::Paused {
            reason: SchedulePauseReason::ByOwner,
        } => RoutineState::Paused,
        ScheduleState::Paused {
            reason: SchedulePauseReason::RepeatedFailure,
        } => RoutineState::Error,
    }
}

fn until(now: DateTime<Utc>, at: DateTime<Utc>) -> Until {
    Until::from_seconds(u64::try_from((at - now).num_seconds()).unwrap_or(0))
}

fn since(now: DateTime<Utc>, at: DateTime<Utc>) -> Elapsed {
    Elapsed::from_seconds(u64::try_from((now - at).num_seconds()).unwrap_or(0))
}

fn row(summary: &ScheduleSummary, now: DateTime<Utc>, owner: &str) -> RoutineRow {
    RoutineRow {
        id: row_ref(&summary.id),
        name: summary.name.clone(),
        owner: owner.to_owned(),
        mine: true,
        shared: false,
        place: RoutinePlace::Cloud,
        state: state(summary.state),
        schedule: Some(CronSchedule {
            cron: five_fields(&summary.cadence.cron),
            zone: ZONE.to_owned(),
        }),
        // Why: the client says when a schedule last fired, not how that run
        // ended, so the row says when and no state.
        last: summary.last_fired_at.map(|at| LastRun {
            state: None,
            ago: since(now, at),
        }),
        next: summary.next_fire_at.map(|at| until(now, at)),
        unread: false,
        elsewhere: false,
    }
}

#[must_use]
pub fn rows(snapshot: &RunSchedulesSnapshot, now: DateTime<Utc>, owner: &str) -> Vec<RoutineRow> {
    snapshot
        .schedules
        .iter()
        .map(|summary| row(summary, now, owner))
        .collect()
}

// Why: what the client holds of one schedule beyond its row: its agent. The
// prompt, the runs and the history are not in the client's summary.
#[must_use]
pub fn facts(snapshot: &RunSchedulesSnapshot, at: &RowRef) -> Option<RoutineFacts> {
    let id = job_id(at);
    let summary = snapshot.schedules.iter().find(|s| s.id == id)?;
    Some(RoutineFacts {
        id: at.clone(),
        agent: summary.agent.to_string(),
        ..RoutineFacts::default()
    })
}

#[must_use]
pub const fn instance_fault(fault: &FeatureFault) -> InstanceFault {
    match fault {
        FeatureFault::CredentialRefused => InstanceFault::SignIn,
        FeatureFault::Forbidden { .. } => InstanceFault::Forbidden,
        FeatureFault::PolicyDenied => InstanceFault::Policy,
        FeatureFault::NotFound { .. } => InstanceFault::Gone,
        FeatureFault::Limit { .. } => InstanceFault::Limit,
        FeatureFault::BelowMinimumVersion => InstanceFault::TooOld,
        FeatureFault::Network { .. } => InstanceFault::Network,
        FeatureFault::Protocol { status } => InstanceFault::Answer(*status),
    }
}

// Why: a read that failed for want of a connection is the section's offline
// page, not a failure with a cause.
#[must_use]
pub const fn offline(snapshot: &RunSchedulesSnapshot) -> bool {
    matches!(
        snapshot.phase,
        FeaturePhase::Error {
            fault: FeatureFault::Network { .. }
        }
    )
}

// Why: what a snapshot answers a read with: its rows once it holds any
// (kept ones included), a refusal when the read failed, nothing while the
// first read is out or the phone is offline.
#[must_use]
pub fn reading(
    snapshot: &RunSchedulesSnapshot,
    now: DateTime<Utc>,
    owner: &str,
) -> Option<ScheduledAnswer> {
    match &snapshot.phase {
        FeaturePhase::Loading => None,
        FeaturePhase::Error { .. } if offline(snapshot) => None,
        FeaturePhase::Error { fault } => Some(ScheduledAnswer::Refused {
            asked: Asked::Read,
            problem: ScheduledProblem::Instance(instance_fault(fault)),
        }),
        FeaturePhase::Empty
        | FeaturePhase::Content
        | FeaturePhase::Stale { .. }
        | FeaturePhase::Waiting => Some(ScheduledAnswer::Rows(rows(snapshot, now, owner))),
    }
}

fn concerns(awaited: &Awaited, change: &ScheduleOutcome) -> bool {
    match (awaited, change) {
        (Awaited::Save { .. }, ScheduleOutcome::Saved { .. }) => true,
        (Awaited::Save { .. }, ScheduleOutcome::Refused { schedule, .. }) => schedule.is_none(),
        (
            Awaited::Save { .. },
            ScheduleOutcome::Fired { .. } | ScheduleOutcome::Deleted { .. },
        ) => false,
        (
            Awaited::Edit { id, .. } | Awaited::Run(id),
            ScheduleOutcome::Saved { schedule }
            | ScheduleOutcome::Deleted { schedule }
            | ScheduleOutcome::Fired { schedule, .. },
        ) => schedule == id,
        (
            Awaited::Edit { id, .. } | Awaited::Run(id),
            ScheduleOutcome::Refused { schedule, .. },
        ) => schedule.as_ref() == Some(id),
    }
}

fn refused(awaited: &Awaited, fault: InstanceFault) -> ScheduledAnswer {
    let asked = match awaited {
        Awaited::Edit { ticket, .. } | Awaited::Save { ticket } => Asked::Edit(*ticket),
        Awaited::Run(id) => Asked::Run(row_ref(id)),
    };
    ScheduledAnswer::Refused {
        asked,
        problem: ScheduledProblem::Instance(fault),
    }
}

// Why: the answer to a request the client has finished, from the change it
// last reported. A change that is another request's (this one's was
// reported over) is taken as kept, the next read showing what holds; a
// create's cannot be, since only its own report names the schedule made.
#[must_use]
pub fn outcome(awaited: &Awaited, change: Option<&ScheduleOutcome>) -> ScheduledAnswer {
    let own = change.filter(|change| concerns(awaited, change));
    match (awaited, own) {
        (_, Some(ScheduleOutcome::Refused { fault, .. })) => {
            refused(awaited, instance_fault(fault))
        },
        (
            Awaited::Save { ticket },
            Some(ScheduleOutcome::Saved { schedule } | ScheduleOutcome::Fired { schedule, .. }),
        ) => ScheduledAnswer::Saved {
            ticket: *ticket,
            id: row_ref(schedule),
        },
        (Awaited::Save { .. }, None | Some(ScheduleOutcome::Deleted { .. })) => {
            refused(awaited, InstanceFault::Answer(None))
        },
        (Awaited::Edit { ticket, .. }, _) => ScheduledAnswer::Kept(*ticket),
        (Awaited::Run(id), _) => ScheduledAnswer::Launched(row_ref(id)),
    }
}
