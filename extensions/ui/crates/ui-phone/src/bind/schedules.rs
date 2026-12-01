//! The schedules: rows with their cadence and state, what the last change
//! came to, and the form cleared and closed once a create is saved.

use systemprompt_mobile::{RunSchedulesSnapshot, ScheduleOutcome, ScheduledJobId};
use systemprompt_models::sessions::{SchedulePauseReason, ScheduleState, ScheduleSummary};

use super::cadence::cadence_words;
use super::words::{fault_words, phase};
use crate::model::{ScheduleDraft, ScheduleNote, ScheduleRow, SchedulesModel};
use crate::platform::HapticKind;
use crate::route::Screen;
use crate::state::PhoneState;

const fn paused_words(state: &ScheduleState) -> Option<&'static str> {
    match state {
        ScheduleState::Active => None,
        ScheduleState::Paused {
            reason: SchedulePauseReason::ByOwner,
        } => Some("Paused"),
        ScheduleState::Paused {
            reason: SchedulePauseReason::RepeatedFailure,
        } => Some("Paused after repeated failures"),
    }
}

fn row(summary: &ScheduleSummary, snapshot: &RunSchedulesSnapshot) -> ScheduleRow {
    ScheduleRow {
        id: summary.id.as_str().to_owned(),
        name: summary.name.clone(),
        agent: summary.agent.to_string(),
        cadence: summary.cadence.cron.clone(),
        every: cadence_words(&summary.cadence.cron),
        paused: paused_words(&summary.state).map(str::to_owned),
        next_at: summary.next_fire_at,
        last_at: summary.last_fired_at,
        changing: snapshot
            .changing
            .iter()
            .flatten()
            .any(|id| *id == summary.id),
    }
}

fn name_of(snapshot: &RunSchedulesSnapshot, schedule: &ScheduledJobId) -> String {
    snapshot
        .schedules
        .iter()
        .find(|summary| summary.id == *schedule)
        .map_or_else(|| "The schedule".to_owned(), |summary| summary.name.clone())
}

fn note(snapshot: &RunSchedulesSnapshot, outcome: &ScheduleOutcome) -> ScheduleNote {
    match outcome {
        ScheduleOutcome::Saved { schedule } => ScheduleNote::Saved {
            name: name_of(snapshot, schedule),
        },
        ScheduleOutcome::Fired { schedule, run } => ScheduleNote::Fired {
            name: name_of(snapshot, schedule),
            run: run.context_id.to_string(),
        },
        ScheduleOutcome::Refused { schedule, fault } => ScheduleNote::Refused {
            why: fault_words(fault),
            create: schedule.is_none(),
        },
    }
}

#[must_use]
pub fn schedules(snapshot: &RunSchedulesSnapshot) -> SchedulesModel {
    SchedulesModel {
        phase: phase(&snapshot.phase),
        rows: snapshot
            .schedules
            .iter()
            .map(|summary| row(summary, snapshot))
            .collect(),
        note: snapshot
            .last_change
            .as_ref()
            .map(|outcome| note(snapshot, outcome)),
        creating: snapshot.changing.iter().any(Option::is_none),
    }
}

fn said(note: &ScheduleNote) -> String {
    match note {
        ScheduleNote::Saved { name } => format!("{name} is saved."),
        ScheduleNote::Fired { name, .. } => format!("{name} started a run."),
        ScheduleNote::Refused { why, .. } => why.clone(),
    }
}

// Why: a changed outcome is said (and a refusal felt), and a create the
// form sent clears the form and pops it once saved, back to the list that
// shows the outcome, or hands it back once refused.
pub(crate) fn changed(s: &mut PhoneState, snapshot: &RunSchedulesSnapshot) {
    let next = schedules(snapshot);
    if next.note != s.schedules.note
        && let Some(note) = &next.note
    {
        if matches!(note, ScheduleNote::Refused { .. }) {
            s.platform().haptic(HapticKind::Refused);
        }
        s.announcements.push(said(note));
    }
    if s.schedule_draft.sent && !next.creating {
        if matches!(next.note, Some(ScheduleNote::Saved { .. })) {
            s.schedule_draft = ScheduleDraft::default();
            if s.routes.top() == &Screen::NewSchedule {
                s.routes.back();
            }
        } else {
            s.schedule_draft.sent = false;
        }
    }
    s.schedules = next;
}
