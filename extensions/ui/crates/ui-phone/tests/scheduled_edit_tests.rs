// Scheduled's edit, delete and duplicate on the phone: an edit and a copy
// open the schedule for its prompt and build the form on what the client
// read, a save updates or creates, a delete is drawn at once and kept or put
// back, and fires that failed in a row show on the row.

use systemprompt_mobile::{FeatureFault, ScheduleOutcome};
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::live::scheduled::{ScheduleBody, ScheduleCall};
use systemprompt_ui_phone::{PhoneState, Screen};
use systemprompt_ui_sections::scheduled::form::{
    FormMode, RoutineFormIntent, dispatch as form_dispatch,
};
use systemprompt_ui_sections::scheduled::list::{RoutineStatus, routine_status};
use systemprompt_ui_sections::scheduled::{
    InstanceFault, ScheduledIntent, ScheduledNoticeTitle, ScheduledPage, ScheduledProblem,
};

use crate::scenes::scheduled::{
    NIGHTLY, PROMPT, at, edit_schedule, hear, job, opened_snapshot, schedule, schedules,
    schedules_failing, snapshot, three,
};
use crate::scheduled_tests::{calls, notice, report};
use crate::support::{COMPACT, has, run, settle, words};

fn saved() -> ScheduleOutcome {
    ScheduleOutcome::Saved {
        schedule: job(NIGHTLY),
    }
}

fn last_call(state: &PhoneState) -> ScheduleCall {
    calls(state).pop().expect("a call")
}

#[test]
fn an_edit_opens_the_schedule_and_the_form_holds_what_the_client_read() {
    let mut state = schedule();
    state.scheduled_intent(ScheduledIntent::Edit(at(NIGHTLY)));
    assert_eq!(calls(&state), vec![ScheduleCall::Open(job(NIGHTLY))]);
    assert_eq!(
        state.scheduled.page,
        ScheduledPage::Detail(at(NIGHTLY)),
        "the page waits for the read"
    );
    hear(&mut state, opened_snapshot(NIGHTLY));
    assert_eq!(state.scheduled.page, ScheduledPage::Form);
    assert_eq!(state.scheduled.editing, Some(at(NIGHTLY)));
    assert_eq!(state.routes.top(), &Screen::NewSchedule);
    assert_eq!(state.routes.depth(), 3, "the form is over the schedule");
    let form = state.scheduled.form.as_ref().expect("the form");
    assert_eq!(form.mode, FormMode::Edit);
    assert_eq!(form.name.text, "Nightly dependency check");
    assert_eq!(form.prompt.text, PROMPT);
    assert_eq!(form.agent.as_deref(), Some("builder"));
    assert_eq!(form.cron_text().as_deref(), Some("0 6 * * *"));
    assert!(form.enabled && !form.dirty());
    assert_eq!(
        last_call(&state),
        ScheduleCall::Close,
        "the client lets the schedule go"
    );
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    let shown = words(&rt);
    assert!(shown.contains("Edit schedule"), "{shown}");
}

#[test]
fn a_saved_edit_updates_the_schedule_and_returns_to_its_page() {
    let mut state = edit_schedule();
    if let Some(form) = state.scheduled.form.as_mut() {
        form.name = TextEdit::new("Nightly check");
    }
    form_dispatch(&mut state, RoutineFormIntent::Save);
    let ScheduleCall::Update(id, body) = last_call(&state) else {
        panic!("an update, not {:?}", last_call(&state));
    };
    assert_eq!(id, job(NIGHTLY));
    assert_eq!(
        body,
        ScheduleBody {
            name: "Nightly check".to_owned(),
            agent: "builder".to_owned(),
            prompt: PROMPT.to_owned(),
            cron: "0 6 * * *".to_owned(),
        }
    );
    report(&mut state, Some(NIGHTLY), saved());
    assert_eq!(state.scheduled.page, ScheduledPage::Detail(at(NIGHTLY)));
    assert_eq!(state.routes.top(), &Screen::Schedule(job(NIGHTLY)));
    assert!(
        !calls(&state)
            .iter()
            .any(|call| matches!(call, ScheduleCall::Pause(_) | ScheduleCall::Resume(_))),
        "the switch was left as it stood"
    );
}

#[test]
fn an_edit_that_switches_the_schedule_off_pauses_it_after_the_update() {
    let mut state = edit_schedule();
    form_dispatch(&mut state, RoutineFormIntent::ToggleEnabled);
    form_dispatch(&mut state, RoutineFormIntent::Save);
    assert!(matches!(last_call(&state), ScheduleCall::Update(..)));
    report(&mut state, Some(NIGHTLY), saved());
    assert_eq!(last_call(&state), ScheduleCall::Pause(job(NIGHTLY)));
}

#[test]
fn an_open_the_instance_refuses_leaves_the_page_and_says_why() {
    let mut state = schedule();
    state.scheduled_intent(ScheduledIntent::Edit(at(NIGHTLY)));
    report(
        &mut state,
        Some(NIGHTLY),
        ScheduleOutcome::Refused {
            schedule: Some(job(NIGHTLY)),
            fault: FeatureFault::PolicyDenied,
        },
    );
    assert_eq!(state.scheduled.page, ScheduledPage::Detail(at(NIGHTLY)));
    assert_eq!(
        notice(&state),
        Some((
            ScheduledNoticeTitle::NotChanged,
            ScheduledProblem::Instance(InstanceFault::Policy)
        ))
    );
}

#[test]
fn a_confirmed_delete_is_drawn_at_once_sent_and_kept() {
    let mut state = schedule();
    state.scheduled_intent(ScheduledIntent::AskDelete(at(NIGHTLY)));
    assert_eq!(calls(&state), Vec::new(), "nothing goes before the confirm");
    state.scheduled_intent(ScheduledIntent::ConfirmDelete);
    assert_eq!(calls(&state), vec![ScheduleCall::Delete(job(NIGHTLY))]);
    assert_eq!(state.scheduled.shown().len(), 2, "drawn ahead");
    assert_eq!(state.scheduled.page, ScheduledPage::List);
    let mut busy = snapshot(three());
    busy.changing = vec![Some(job(NIGHTLY))];
    hear(&mut state, busy);
    let mut fewer = three();
    fewer.retain(|summary| summary.id != job(NIGHTLY));
    let mut done = snapshot(fewer);
    done.last_change = Some(ScheduleOutcome::Deleted {
        schedule: job(NIGHTLY),
    });
    hear(&mut state, done);
    assert_eq!(state.scheduled.shown().len(), 2);
    assert_eq!(state.scheduled.optimism.len(), 0);
    assert_eq!(notice(&state), None);
    assert_eq!(state.routes.top(), &Screen::Schedules);
}

#[test]
fn a_delete_the_instance_refuses_puts_the_row_back() {
    let mut state = schedules();
    state.scheduled_intent(ScheduledIntent::AskDelete(at(NIGHTLY)));
    state.scheduled_intent(ScheduledIntent::ConfirmDelete);
    report(
        &mut state,
        Some(NIGHTLY),
        ScheduleOutcome::Refused {
            schedule: Some(job(NIGHTLY)),
            fault: FeatureFault::PolicyDenied,
        },
    );
    assert_eq!(state.scheduled.shown().len(), 3, "the row is back");
    assert_eq!(
        notice(&state),
        Some((
            ScheduledNoticeTitle::NotChanged,
            ScheduledProblem::Instance(InstanceFault::Policy)
        ))
    );
}

#[test]
fn a_duplicate_opens_a_new_schedules_form_filled_from_the_one_copied() {
    let mut state = schedules();
    state.scheduled_intent(ScheduledIntent::Duplicate(at(NIGHTLY)));
    assert_eq!(calls(&state), vec![ScheduleCall::Open(job(NIGHTLY))]);
    hear(&mut state, opened_snapshot(NIGHTLY));
    assert_eq!(state.scheduled.page, ScheduledPage::Form);
    assert_eq!(state.scheduled.editing, None);
    assert_eq!(state.routes.top(), &Screen::NewSchedule);
    assert_eq!(state.routes.depth(), 2);
    let form = state.scheduled.form.as_ref().expect("the form");
    assert_eq!(form.mode, FormMode::Create);
    let name = form.name.text.clone();
    assert!(
        name.contains("Nightly dependency check") && name != "Nightly dependency check",
        "{name}"
    );
    assert_eq!(form.prompt.text, PROMPT);
    assert_eq!(notice(&state), None);
    form_dispatch(&mut state, RoutineFormIntent::Save);
    let ScheduleCall::Create(body) = last_call(&state) else {
        panic!("a create, not {:?}", last_call(&state));
    };
    assert_eq!(body.name, name);
    assert_eq!(body.prompt, PROMPT);
    assert_eq!(body.cron, "0 6 * * *");
}

#[test]
fn fires_that_failed_in_a_row_show_on_the_row_in_two_lines_that_wrap() {
    let state = schedules_failing();
    let rows = state.scheduled.shown();
    let nightly = rows.iter().find(|r| r.id == at(NIGHTLY)).expect("the row");
    assert_eq!(nightly.failures, 3);
    assert_eq!(routine_status(nightly), RoutineStatus::Failing);
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    let shown = words(&rt);
    assert!(shown.contains("3 failed in a row"), "{shown}");
    assert!(shown.contains("Last run failed"), "{shown}");
    for part in ["next", "last"] {
        assert!(has(&rt, &format!("routine-{NIGHTLY}-{part}")));
    }
}
