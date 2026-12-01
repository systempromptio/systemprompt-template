//! The schedules: each in words, with what is in flight and what the last
//! change did.

use systemprompt_mobile::{RunSchedulesSnapshot, ScheduleOutcome};
use systemprompt_models::sessions::{SchedulePauseReason, ScheduleState, ScheduleSummary};

use super::words::{fault_words, phase};
use crate::clock::cadence;
use crate::model::{ScheduleRow, SchedulesModel};
use crate::platform::HapticKind;
use crate::state::PhoneState;

const fn paused_words(state: &ScheduleState) -> Option<&'static str> {
    match state {
        ScheduleState::Active => None,
        ScheduleState::Paused {
            reason: SchedulePauseReason::ByOwner,
        } => Some("Paused"),
        ScheduleState::Paused {
            reason: SchedulePauseReason::RepeatedFailure,
        } => Some("Paused after failing repeatedly"),
    }
}

fn row(summary: &ScheduleSummary, snapshot: &RunSchedulesSnapshot) -> ScheduleRow {
    ScheduleRow {
        id: summary.id.to_string(),
        name: summary.name.clone(),
        agent: summary.agent.to_string(),
        cadence: cadence(&summary.cadence.cron),
        next_at: summary.next_fire_at,
        paused: paused_words(&summary.state).map(str::to_owned),
        changing: snapshot
            .changing
            .iter()
            .any(|changing| changing.as_ref() == Some(&summary.id)),
    }
}

#[must_use]
pub fn schedules(snapshot: &RunSchedulesSnapshot) -> SchedulesModel {
    let name_of = |schedule: &systemprompt_identifiers::ScheduledJobId| {
        snapshot
            .schedules
            .iter()
            .find(|summary| summary.id == *schedule)
            .map_or_else(|| "the schedule".to_owned(), |summary| summary.name.clone())
    };
    let (fault, started) = match &snapshot.last_change {
        Some(ScheduleOutcome::Refused { fault, .. }) => (Some(fault_words(fault)), None),
        Some(ScheduleOutcome::Fired { schedule, .. }) => (
            None,
            Some(format!("Started a run from {}.", name_of(schedule))),
        ),
        Some(ScheduleOutcome::Saved { .. }) | None => (None, None),
    };
    SchedulesModel {
        phase: phase(&snapshot.phase),
        rows: snapshot
            .schedules
            .iter()
            .map(|summary| row(summary, snapshot))
            .collect(),
        creating: snapshot.changing.iter().any(Option::is_none),
        fault,
        started,
    }
}

/// Applies a schedules snapshot: a create the instance saved closes the
/// form, and a refusal or a fired run is announced once.
pub(super) fn apply(s: &mut PhoneState, snapshot: &RunSchedulesSnapshot) {
    let next = schedules(snapshot);
    let saved = matches!(snapshot.last_change, Some(ScheduleOutcome::Saved { .. }));
    if s.schedules.creating && !next.creating && saved {
        s.close_schedule_form();
        s.announcements.push("Schedule created.".to_owned());
    }
    if let Some(why) = next
        .fault
        .as_ref()
        .filter(|why| s.schedules.fault.as_ref() != Some(*why))
    {
        s.platform().haptic(HapticKind::Refused);
        s.announcements.push(why.clone());
    }
    if let Some(words) = next
        .started
        .as_ref()
        .filter(|words| s.schedules.started.as_ref() != Some(*words))
    {
        s.announcements.push(words.clone());
    }
    s.schedules = next;
}
