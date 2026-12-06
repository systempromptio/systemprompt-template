// Scheduled on the phone: the section served over the client's schedules.
// The client's snapshots become the section's rows, each request becomes a
// call or a stated refusal, what the client reports answers the request
// that waited for it, and the route stack follows the section's page.

use systemprompt_mobile::{FeatureFault, FeaturePhase, ScheduleOutcome, ScheduleState};
use systemprompt_ui_phone::bind::scheduled::five_fields;
use systemprompt_ui_phone::components::locale::Locale;
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::live::scheduled::{
    Awaited, Purpose, Route, ScheduleBody, ScheduleCall, route,
};
use systemprompt_ui_phone::view::BACK_KEY;
use systemprompt_ui_phone::{Destination, HapticKind, Intent, PhoneState, Screen};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::form::{
    RoutineDraft, RoutineFormIntent, RoutineTrigger, RoutineWhen, dispatch as form_dispatch,
};
use systemprompt_ui_sections::scheduled::model::{RoutinePlace, RoutineState, ScheduledLoad};
use systemprompt_ui_sections::scheduled::{
    InstanceFault, ScheduledAsked, ScheduledCapability, ScheduledIntent, ScheduledNoticeTitle,
    ScheduledPage, ScheduledPort, ScheduledProblem, ScheduledRequest, ScheduledState, Ticket,
};

use crate::scenes::scheduled::{
    NIGHTLY, TRIAGE, WEEKLY, at, hear, job, schedules, snapshot, summary, three,
};
use crate::support::{COMPACT, has, run, settle, signed_in, tap, words};

const MADE: &str = "3e4f5a6b-7c8d-4e9f-8a1b-2c3d4e5f6a7b";

// Every intent the phone has queued or handed on.
pub(crate) fn asked(state: &PhoneState) -> Vec<Intent> {
    state.sent.iter().chain(&state.outbox).cloned().collect()
}

pub(crate) fn calls(state: &PhoneState) -> Vec<ScheduleCall> {
    asked(state)
        .into_iter()
        .filter_map(|intent| match intent {
            Intent::Schedule(call) => Some(call),
            _ => None,
        })
        .collect()
}

// The client showing a call in flight, then reporting what it came to.
pub(crate) fn report(state: &mut PhoneState, flying: Option<&str>, change: ScheduleOutcome) {
    let mut busy = snapshot(three());
    busy.changing = vec![flying.map(job)];
    hear(state, busy);
    let mut done = snapshot(three());
    done.last_change = Some(change);
    hear(state, done);
}

pub(crate) fn notice(state: &PhoneState) -> Option<(ScheduledNoticeTitle, ScheduledProblem)> {
    state.scheduled.notice.map(|n| (n.title, n.problem))
}

#[test]
fn choosing_schedules_reads_them_and_a_snapshot_becomes_the_sections_rows() {
    let (mut state, _) = signed_in(COMPACT);
    state.go(Destination::Schedules);
    assert!(asked(&state).contains(&Intent::Refresh(Screen::Schedules)));
    assert_eq!(state.scheduled.load(), ScheduledLoad::Loading);
    hear(&mut state, snapshot(three()));
    let rows = state.scheduled.shown();
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .all(|r| r.mine && r.place == RoutinePlace::Cloud)
    );
    let state_of = |id: &str| rows.iter().find(|r| r.id == at(id)).map(|r| r.state);
    assert_eq!(state_of(NIGHTLY), Some(RoutineState::Active));
    assert_eq!(state_of(WEEKLY), Some(RoutineState::Paused));
    assert_eq!(
        state_of(TRIAGE),
        Some(RoutineState::Error),
        "paused after repeated failures cannot run"
    );
    let triage = rows.iter().find(|r| r.id == at(TRIAGE)).expect("the row");
    let schedule = triage.schedule.as_ref().expect("its schedule");
    assert_eq!(
        (schedule.cron.as_str(), schedule.zone.as_str()),
        ("0 9 * * 1-5", "UTC"),
        "the scheduler's seconds field is dropped"
    );
    assert_eq!(five_fields("*/5 * * * *"), "*/5 * * * *");
}

#[test]
fn a_pause_is_drawn_at_once_sent_once_and_kept_when_the_client_says_so() {
    let mut state = schedules();
    state.scheduled_intent(ScheduledIntent::Pause(at(NIGHTLY)));
    assert_eq!(calls(&state), vec![ScheduleCall::Pause(job(NIGHTLY))]);
    let drawn = |s: &PhoneState| {
        s.scheduled
            .shown()
            .iter()
            .find(|r| r.id == at(NIGHTLY))
            .map(|r| r.state)
    };
    assert_eq!(drawn(&state), Some(RoutineState::Paused), "drawn ahead");
    hear(&mut state, snapshot(three()));
    assert_eq!(
        state.scheduled.optimism.len(),
        1,
        "a snapshot from before the call does not answer it"
    );
    report(
        &mut state,
        Some(NIGHTLY),
        ScheduleOutcome::Saved {
            schedule: job(NIGHTLY),
        },
    );
    assert!(state.scheduled.optimism.is_empty(), "the read shows it");
    assert_eq!(notice(&state), None);
}

#[test]
fn a_refused_change_is_put_back_felt_and_said_in_the_instances_words() {
    let (mut state, platform) = signed_in(COMPACT);
    state.go(Destination::Schedules);
    hear(&mut state, snapshot(three()));
    state.scheduled_intent(ScheduledIntent::Pause(at(NIGHTLY)));
    report(
        &mut state,
        Some(NIGHTLY),
        ScheduleOutcome::Refused {
            schedule: Some(job(NIGHTLY)),
            fault: FeatureFault::PolicyDenied,
        },
    );
    assert_eq!(state.scheduled.optimism.len(), 0);
    assert_eq!(
        notice(&state),
        Some((
            ScheduledNoticeTitle::NotChanged,
            ScheduledProblem::Instance(InstanceFault::Policy)
        ))
    );
    assert_eq!(platform.haptics(), vec![HapticKind::Refused]);
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    let shown = words(&rt);
    assert!(
        shown.contains("A policy of the instance refused this"),
        "{shown}"
    );
}

#[test]
fn run_now_is_felt_sent_and_said_once_the_client_fires_it() {
    let (mut state, platform) = signed_in(COMPACT);
    state.go(Destination::Schedules);
    hear(&mut state, snapshot(three()));
    state.scheduled_intent(ScheduledIntent::RunNow(at(NIGHTLY)));
    assert_eq!(calls(&state), vec![ScheduleCall::RunNow(job(NIGHTLY))]);
    assert_eq!(platform.haptics(), vec![HapticKind::Commit]);
    assert_eq!(state.scheduled.launching, Some(at(NIGHTLY)));
    report(
        &mut state,
        Some(NIGHTLY),
        ScheduleOutcome::Saved {
            schedule: job(NIGHTLY),
        },
    );
    assert_eq!(state.scheduled.launching, None);
    let toast = state.overlay.toasts.shown().first().expect("a toast");
    assert_eq!(toast.spec.title, "Nightly dependency check started a run");
}

fn composing() -> PhoneState {
    let mut state = schedules();
    state.scheduled_intent(ScheduledIntent::NewTask);
    state
}

fn fill(state: &mut PhoneState, trigger: RoutineTrigger) {
    if let Some(form) = state.scheduled().form.as_mut() {
        form.name = TextEdit::new("Weekday triage");
        form.prompt = TextEdit::new("Triage the inbox.");
    }
    form_dispatch(state, RoutineFormIntent::SetTrigger(trigger));
}

#[test]
fn the_form_is_pushed_with_the_phones_agents_and_a_save_creates_the_schedule() {
    let mut state = composing();
    assert_eq!(state.routes.top(), &Screen::NewSchedule);
    assert!(asked(&state).contains(&Intent::Refresh(Screen::NewSchedule)));
    let form = state.scheduled.form.as_ref().expect("the form");
    let offered: Vec<&str> = form.choices.agents.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(
        offered,
        state
            .conversation
            .agents
            .iter()
            .map(|agent| agent.name.as_str())
            .collect::<Vec<_>>()
    );
    assert!(form.choices.agent_required && form.agent.is_some());
    assert_eq!(form.zone, "UTC");
    fill(&mut state, RoutineTrigger::Weekdays);
    form_dispatch(&mut state, RoutineFormIntent::Save);
    let sent = calls(&state);
    let [
        ScheduleCall::Create(ScheduleBody {
            name, cron, agent, ..
        }),
    ] = sent.as_slice()
    else {
        panic!("one create, not {sent:?}");
    };
    assert_eq!(name, "Weekday triage");
    assert_eq!(Some(agent), state.agent_names().first());
    assert!(cron.ends_with("9 * * 1-5"), "{cron}");
    let mut busy = snapshot(three());
    busy.changing = vec![None];
    hear(&mut state, busy);
    assert_eq!(state.routes.top(), &Screen::NewSchedule, "still saving");
    let mut made = three();
    made.push(summary(MADE, "Weekday triage", cron, ScheduleState::Active));
    let mut done = snapshot(made);
    done.last_change = Some(ScheduleOutcome::Saved {
        schedule: job(MADE),
    });
    hear(&mut state, done);
    assert_eq!(state.scheduled.page, ScheduledPage::Detail(at(MADE)));
    assert_eq!(state.routes.top(), &Screen::Schedule(job(MADE)));
    assert_eq!(state.routes.depth(), 2, "the form is gone from the stack");
}

#[test]
fn a_create_the_instance_refuses_stays_on_the_form_with_its_words() {
    let mut state = composing();
    fill(&mut state, RoutineTrigger::Daily);
    form_dispatch(&mut state, RoutineFormIntent::Save);
    let mut busy = snapshot(three());
    busy.changing = vec![None];
    hear(&mut state, busy);
    let mut done = snapshot(three());
    done.last_change = Some(ScheduleOutcome::Refused {
        schedule: None,
        fault: FeatureFault::Protocol { status: Some(422) },
    });
    hear(&mut state, done);
    assert_eq!(state.routes.top(), &Screen::NewSchedule);
    let form = state.scheduled.form.as_ref().expect("the form");
    assert!(!form.saving);
    let fault = form.fault.clone().unwrap_or_default();
    assert!(fault.contains("422"), "{fault}");
    assert_eq!(form.name.text, "Weekday triage", "the draft is kept");
}

#[test]
fn what_a_create_cannot_carry_is_refused_on_the_form_before_anything_is_sent() {
    let mut state = composing();
    fill(&mut state, RoutineTrigger::Manual);
    form_dispatch(&mut state, RoutineFormIntent::Save);
    assert_eq!(calls(&state), Vec::new());
    let fault = state
        .scheduled
        .form
        .as_ref()
        .and_then(|form| form.fault.clone())
        .unwrap_or_default();
    assert!(fault.contains("no repeating schedule"), "{fault}");
}

fn draft(when: RoutineWhen) -> Box<RoutineDraft> {
    Box::new(RoutineDraft {
        name: "n".to_owned(),
        prompt: "p".to_owned(),
        agent: Some("builder".to_owned()),
        when,
        enabled: true,
        ..RoutineDraft::default()
    })
}

fn cron(zone: &str) -> RoutineWhen {
    RoutineWhen::Cron {
        cron: "0 6 * * *".to_owned(),
        zone: zone.to_owned(),
    }
}

#[test]
fn every_request_has_its_route_and_what_the_client_lacks_is_withheld_by_name() {
    let mut section = ScheduledState::default();
    let ticket = section.ticket();
    let id = at(NIGHTLY);
    the_reads_and_opens_have_their_routes(&id);
    the_changes_are_called(ticket, &id);
    what_the_client_lacks_is_withheld(ticket, id);
}

fn withheld(asked: ScheduledAsked, capability: ScheduledCapability) -> Route {
    Route::Refused(asked, ScheduledProblem::Withheld { capability })
}

fn opens(purpose: Purpose) -> Route {
    Route::Call(
        ScheduleCall::Open(job(NIGHTLY)),
        Awaited::Open {
            id: job(NIGHTLY),
            purpose,
        },
    )
}

fn the_reads_and_opens_have_their_routes(id: &RowRef) {
    assert_eq!(route(ScheduledRequest::Read), Route::Read);
    assert_eq!(route(ScheduledRequest::Sync), Route::Refresh);
    assert_eq!(route(ScheduledRequest::Compose(None)), Route::Compose);
    assert_eq!(
        route(ScheduledRequest::Compose(Some(id.clone()))),
        opens(Purpose::Edit)
    );
}

fn the_changes_are_called(ticket: Ticket, id: &RowRef) {
    assert_eq!(
        route(ScheduledRequest::SetEnabled {
            ticket,
            id: id.clone(),
            on: true
        }),
        Route::Call(
            ScheduleCall::Resume(job(NIGHTLY)),
            Awaited::Edit {
                ticket,
                id: job(NIGHTLY)
            }
        )
    );
    assert_eq!(
        route(ScheduledRequest::Delete {
            ticket,
            id: id.clone()
        }),
        Route::Call(
            ScheduleCall::Delete(job(NIGHTLY)),
            Awaited::Edit {
                ticket,
                id: job(NIGHTLY)
            }
        )
    );
    assert_eq!(
        route(ScheduledRequest::Duplicate {
            ticket,
            id: id.clone(),
            name: "copy".to_owned()
        }),
        opens(Purpose::Duplicate {
            ticket,
            name: "copy".to_owned()
        })
    );
    let mut switched_off = draft(cron("UTC"));
    switched_off.enabled = false;
    assert_eq!(
        route(ScheduledRequest::Save {
            ticket,
            editing: Some(id.clone()),
            draft: switched_off
        }),
        Route::Call(
            ScheduleCall::Update(
                job(NIGHTLY),
                ScheduleBody {
                    name: "n".to_owned(),
                    agent: "builder".to_owned(),
                    prompt: "p".to_owned(),
                    cron: "0 6 * * *".to_owned(),
                }
            ),
            Awaited::Update {
                ticket,
                id: job(NIGHTLY),
                enabled: false
            }
        ),
        "an update keeps the pause, so a draft switched off is carried"
    );
}

fn what_the_client_lacks_is_withheld(ticket: Ticket, id: RowRef) {
    assert_eq!(
        route(ScheduledRequest::MoveHere {
            ticket,
            id: id.clone()
        }),
        withheld(ScheduledAsked::Edit(ticket), ScheduledCapability::MoveHere)
    );
    assert_eq!(
        route(ScheduledRequest::Save {
            ticket,
            editing: None,
            draft: draft(cron("Europe/Amsterdam"))
        }),
        withheld(ScheduledAsked::Edit(ticket), ScheduledCapability::TimeZone)
    );
    let mut paused = draft(cron("UTC"));
    paused.enabled = false;
    assert_eq!(
        route(ScheduledRequest::Save {
            ticket,
            editing: None,
            draft: paused
        }),
        withheld(
            ScheduledAsked::Edit(ticket),
            ScheduledCapability::StartPaused
        )
    );
    assert_eq!(
        route(ScheduledRequest::ShowRuns(id.clone())),
        withheld(ScheduledAsked::Runs, ScheduledCapability::Runs)
    );
    assert_eq!(route(ScheduledRequest::Credentials), Route::NoCredentials);
    assert_eq!(
        route(ScheduledRequest::Revoke(id)),
        withheld(ScheduledAsked::Revoke, ScheduledCapability::Credentials)
    );
}

#[test]
fn a_withheld_change_is_put_back_and_the_page_names_what_is_withheld() {
    let mut state = schedules();
    state.scheduled_intent(ScheduledIntent::MoveHere(at(NIGHTLY)));
    assert_eq!(calls(&state), Vec::new());
    assert_eq!(
        state.scheduled.shown().len(),
        3,
        "the rows are as they were"
    );
    assert_eq!(
        notice(&state),
        Some((
            ScheduledNoticeTitle::NotChanged,
            ScheduledProblem::Withheld {
                capability: ScheduledCapability::MoveHere
            }
        ))
    );
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    let shown = words(&rt);
    assert!(
        shown.contains("Moving a task to this device is not available on this device yet."),
        "{shown}"
    );
}

#[test]
fn the_stack_follows_the_sections_page_and_back_is_the_sections() {
    let mut state = schedules();
    assert_eq!(state.routes.depth(), 1);
    state.open_schedule(&job(NIGHTLY));
    assert_eq!(state.routes.top(), &Screen::Schedule(job(NIGHTLY)));
    assert!(state.back());
    assert_eq!(state.scheduled.page, ScheduledPage::List);
    assert_eq!(state.routes.top(), &Screen::Schedules);

    state.scheduled_intent(ScheduledIntent::NewTask);
    assert!(state.back(), "a form nothing was typed in closes");
    assert_eq!(state.routes.top(), &Screen::Schedules);

    state.scheduled_intent(ScheduledIntent::NewTask);
    fill(&mut state, RoutineTrigger::Daily);
    assert!(state.back());
    assert_eq!(
        state.routes.top(),
        &Screen::NewSchedule,
        "a form with a draft asks before it drops it"
    );
    assert!(
        state
            .scheduled
            .form
            .as_ref()
            .is_some_and(|f| f.discard_open)
    );
    form_dispatch(&mut state, RoutineFormIntent::ConfirmDiscard);
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::Schedules,
        "the poll follows"
    );
}

#[test]
fn the_credentials_pane_is_pushed_over_the_form_and_back_returns_to_it() {
    let mut state = composing();
    form_dispatch(&mut state, RoutineFormIntent::ManageCredentials);
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::ScheduleCredentials);
    assert_eq!(rt.state.routes.depth(), 3);
    tap(&mut rt, BACK_KEY);
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::NewSchedule);
    assert_eq!(rt.state.scheduled.page, ScheduledPage::Form);
}

#[test]
fn leaving_and_choosing_schedules_again_starts_at_the_list() {
    let mut state = schedules();
    state.open_schedule(&job(NIGHTLY));
    state.go(Destination::Runs);
    assert_eq!(state.routes.top(), &Screen::Runs);
    let mut rt = run(state, COMPACT, false);
    settle(&mut rt);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::Runs,
        "another destination is left alone"
    );
    rt.update(|s, _| s.go(Destination::Schedules));
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Schedules);
    assert_eq!(rt.state.scheduled.page, ScheduledPage::List);
}

#[test]
fn a_route_names_a_schedule_and_one_that_is_gone_falls_back_to_the_list() {
    let mut state = schedules();
    assert!(state.open_route(&format!("schedules/{NIGHTLY}")));
    assert_eq!(state.routes.top(), &Screen::Schedule(job(NIGHTLY)));
    let mut fewer = three();
    fewer.retain(|s| s.id != job(NIGHTLY));
    hear(&mut state, snapshot(fewer));
    assert_eq!(state.scheduled.page, ScheduledPage::List);
    assert_eq!(state.routes.top(), &Screen::Schedules);
}

#[test]
fn a_failed_read_says_why_an_unreachable_instance_is_offline_and_retry_reads_again() {
    let mut state = crate::scenes::scheduled::schedules_error();
    let ScheduledLoad::Failed { cause } = state.scheduled.load() else {
        panic!("a failed read, not {:?}", state.scheduled.load());
    };
    assert!(cause.contains("503"), "{cause}");
    let before = asked(&state).len();
    state.scheduled_intent(ScheduledIntent::Retry);
    assert_eq!(state.scheduled.load(), ScheduledLoad::Loading);
    assert!(asked(&state)[before..].contains(&Intent::Refresh(Screen::Schedules)));

    let mut down = snapshot(Vec::new());
    down.phase = FeaturePhase::Error {
        fault: FeatureFault::Network {
            failure: systemprompt_mobile::TransportFailure::Connect,
        },
    };
    hear(&mut state, down);
    assert_eq!(state.scheduled.load(), ScheduledLoad::Offline);
    hear(&mut state, snapshot(three()));
    assert_eq!(state.scheduled.load(), ScheduledLoad::Ready);
}

#[test]
fn the_list_is_drawn_by_the_shared_view_and_a_rows_menu_opens_in_the_overlay() {
    let mut rt = run(schedules(), COMPACT, false);
    settle(&mut rt);
    assert!(has(&rt, "scheduled-list"));
    let shown = words(&rt);
    assert!(shown.contains("Nightly dependency check"), "{shown}");
    tap(&mut rt, &format!("routine-{NIGHTLY}-more"));
    settle(&mut rt);
    assert_eq!(rt.state.scheduled.menu, Some(at(NIGHTLY)));
    tap(&mut rt, &format!("routine-{NIGHTLY}-run"));
    settle(&mut rt);
    assert_eq!(calls(&rt.state), vec![ScheduleCall::RunNow(job(NIGHTLY))]);
    assert_eq!(rt.state.scheduled.menu, None);
}

#[test]
fn the_section_speaks_the_phones_language() {
    let (mut state, _) = signed_in(COMPACT);
    state.locale = Locale::Nl;
    state.go(Destination::Schedules);
    assert_eq!(state.scheduled.locale, Locale::Nl);
    hear(&mut state, snapshot(three()));
    assert_eq!(state.scheduled.shown()[0].owner, "Jij");
}
