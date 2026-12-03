// Scheduled's scenes: the phone fed the snapshots its client would report,
// then pressed as a person would, so each picture is a state the section
// reaches by itself.

use chrono::TimeDelta;
use systemprompt_identifiers::{AgentName, ScheduledJobId};
use systemprompt_mobile::{
    FeatureFault, FeaturePhase, RunSchedulesSnapshot, ScheduleOutcome, SchedulePauseReason,
    ScheduleState, ScheduleSummary, WorkspaceSource,
};
use systemprompt_models::sessions::ScheduleCadence;
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::live::Update;
use systemprompt_ui_phone::{Destination, PhoneState, bind};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::form::{RoutineFormIntent, RoutineTrigger, dispatch};
use systemprompt_ui_sections::scheduled::{ScheduledIntent, ScheduledPort};

use crate::support::{minutes_ago, now};

pub(crate) const NIGHTLY: &str = "8b1f3c52-6a4e-4c2b-9f0d-2e7a5b9c1d34";
pub(crate) const WEEKLY: &str = "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f";
pub(crate) const TRIAGE: &str = "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a";

pub(crate) fn job(id: &str) -> ScheduledJobId {
    ScheduledJobId::try_new(id).expect("a schedule id")
}

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

pub(crate) fn summary(id: &str, name: &str, cron: &str, state: ScheduleState) -> ScheduleSummary {
    ScheduleSummary {
        id: job(id),
        name: name.to_owned(),
        agent: AgentName::try_new("builder").expect("an agent name"),
        workspace: WorkspaceSource::None,
        cadence: ScheduleCadence {
            cron: cron.to_owned(),
        },
        state,
        next_fire_at: Some(now() + TimeDelta::hours(21)),
        last_fired_at: Some(minutes_ago(180)),
        consecutive_failures: 0,
        created_at: minutes_ago(60 * 24),
    }
}

pub(crate) fn snapshot(schedules: Vec<ScheduleSummary>) -> RunSchedulesSnapshot {
    RunSchedulesSnapshot {
        phase: if schedules.is_empty() {
            FeaturePhase::Empty
        } else {
            FeaturePhase::Content
        },
        schedules,
        opened: None,
        changing: Vec::new(),
        last_change: None,
        refreshed_at: Some(now()),
    }
}

pub(crate) fn three() -> Vec<ScheduleSummary> {
    vec![
        summary(
            NIGHTLY,
            "Nightly dependency check",
            "0 6 * * *",
            ScheduleState::Active,
        ),
        summary(
            WEEKLY,
            "Weekly report",
            "30 8 * * 1",
            ScheduleState::Paused {
                reason: SchedulePauseReason::ByOwner,
            },
        ),
        summary(
            TRIAGE,
            "Weekday triage of the inbox and the open pull requests",
            "0 0 9 * * 1-5",
            ScheduleState::Paused {
                reason: SchedulePauseReason::RepeatedFailure,
            },
        ),
    ]
}

pub(crate) fn hear(state: &mut PhoneState, heard: RunSchedulesSnapshot) {
    bind::apply(state, Update::Schedules(heard));
}

// Schedules chosen in the drawer, before the client has answered.
pub(crate) fn opened() -> PhoneState {
    let mut state = super::home();
    state.go(Destination::Schedules);
    state
}

pub(crate) fn schedules() -> PhoneState {
    let mut state = opened();
    hear(&mut state, snapshot(three()));
    state
}

pub(crate) fn schedules_loading() -> PhoneState {
    opened()
}

pub(crate) fn schedules_empty() -> PhoneState {
    let mut state = opened();
    hear(&mut state, snapshot(Vec::new()));
    state
}

pub(crate) fn schedules_error() -> PhoneState {
    let mut state = opened();
    let mut failed = snapshot(Vec::new());
    failed.phase = FeaturePhase::Error {
        fault: FeatureFault::Protocol { status: Some(503) },
    };
    hear(&mut state, failed);
    state
}

pub(crate) fn schedules_menu() -> PhoneState {
    let mut state = schedules();
    state.scheduled_intent(ScheduledIntent::ToggleMenu(at(NIGHTLY)));
    state
}

// A pause the instance refused: the row is put back and the page says why.
pub(crate) fn schedules_refused() -> PhoneState {
    let mut state = schedules();
    state.scheduled_intent(ScheduledIntent::Pause(at(NIGHTLY)));
    let mut busy = snapshot(three());
    busy.changing = vec![Some(job(NIGHTLY))];
    hear(&mut state, busy);
    let mut refused = snapshot(three());
    refused.last_change = Some(ScheduleOutcome::Refused {
        schedule: Some(job(NIGHTLY)),
        fault: FeatureFault::PolicyDenied,
    });
    hear(&mut state, refused);
    state
}

pub(crate) fn schedule() -> PhoneState {
    let mut state = schedules();
    state.open_schedule(&job(NIGHTLY));
    state
}

pub(crate) fn schedule_delete() -> PhoneState {
    let mut state = schedule();
    state.scheduled_intent(ScheduledIntent::AskDelete(at(NIGHTLY)));
    state
}

fn form(trigger: RoutineTrigger) -> PhoneState {
    let mut state = schedules();
    state.scheduled_intent(ScheduledIntent::NewTask);
    if let Some(form) = state.scheduled().form.as_mut() {
        form.name = TextEdit::new("Weekday triage");
        form.prompt = TextEdit::new("Triage the inbox and label what needs a reply today.");
    }
    dispatch(&mut state, RoutineFormIntent::SetTrigger(trigger));
    state
}

pub(crate) fn new_schedule() -> PhoneState {
    form(RoutineTrigger::Weekdays)
}

pub(crate) fn new_schedule_blank() -> PhoneState {
    let mut state = schedules();
    state.scheduled_intent(ScheduledIntent::NewTask);
    state
}

pub(crate) fn new_schedule_cron() -> PhoneState {
    let mut state = form(RoutineTrigger::Cron);
    if let Some(form) = state.scheduled().form.as_mut() {
        form.cron = TextEdit::new("15 7 * * 1-5");
    }
    state
}

pub(crate) fn new_schedule_refused() -> PhoneState {
    let mut state = form(RoutineTrigger::Manual);
    dispatch(&mut state, RoutineFormIntent::Save);
    state
}
