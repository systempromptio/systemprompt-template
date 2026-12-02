// The schedules destination: in the drawer after Runs, its rows with the
// cadence in words, the next run and why one is paused in words beside its
// mark, pause, resume and run now each sent once, the form that creates one
// on its own pushed page (its draft kept when backed out of, popped once
// saved), what the last change came to, an empty list as one line, stale
// rows with when they are from, and the binding from the client.
#![expect(clippy::expect_used, reason = "a test helper fails by panicking")]

use chrono::TimeDelta;
use systemprompt_identifiers::{AgentName, ScheduledJobId};
use systemprompt_mobile::{
    FeatureFault, FeaturePhase, RunSchedulesSnapshot, ScheduleOutcome, SchedulePauseReason,
    ScheduleState, ScheduleSummary, WorkspaceSource,
};
use systemprompt_models::sessions::ScheduleCadence;
use systemprompt_ui_phone::bind::{self, schedules};
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::live::Update;
use systemprompt_ui_phone::model::{ListPhase, ScheduleNote};
use systemprompt_ui_phone::view::TOGGLE_KEY;
use systemprompt_ui_phone::{Destination, HapticKind, Intent, Screen};

use crate::scenes;
use crate::support::{
    COMPACT, assert_labelled, assert_touch, find, has, minutes_ago, now, run, settle, signed_in,
    tap, words,
};

const ID: &str = "8b1f3c52-6a4e-4c2b-9f0d-2e7a5b9c1d34";

#[test]
fn schedules_sit_in_the_drawer_after_runs_and_open_with_a_refresh() {
    let all = Destination::ALL;
    let runs = all.iter().position(|d| *d == Destination::Runs);
    let schedules = all.iter().position(|d| *d == Destination::Schedules);
    assert_eq!(schedules, runs.map(|at| at + 1));
    assert_eq!(Screen::Schedules.key(), "screen-schedules");
    assert_eq!(Destination::Schedules.key(), "nav-schedules");
    let (state, _) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, TOGGLE_KEY);
    settle(&mut rt);
    let label = find(&rt, "nav-schedules").label.unwrap_or_default();
    assert!(label.contains("Schedules"), "{label}");
    tap(&mut rt, "nav-schedules");
    settle(&mut rt);
    assert_eq!(rt.state.routes.root(), &Screen::Schedules);
    assert!(rt.state.sent.contains(&Intent::Refresh(Screen::Schedules)));
}

#[test]
fn rows_show_the_cadence_the_next_run_and_a_paused_mark() {
    let rt = run(scenes::schedules(), COMPACT, false);
    let first = find(&rt, "schedule-s1").label.unwrap_or_default();
    assert!(
        first.contains("0 6 * * *") && first.contains("next run 1 Dec 2026, 06:00 UTC"),
        "{first}"
    );
    let shown = words(&rt);
    assert!(shown.contains("in 21 h"));
    assert!(
        shown.contains("Every day at 06:00 UTC · builder") && !shown.contains("builder · 0 6"),
        "the cadence is in words: {shown}"
    );
    assert!(
        shown.contains("Paused after repeated failures"),
        "why a schedule is paused is in its row's text, not only its mark"
    );
    let second = find(&rt, "schedule-s2").label.unwrap_or_default();
    assert!(
        second.contains("Paused after repeated failures"),
        "{second}"
    );
    assert!(has(&rt, "schedule-s1-pause") && has(&rt, "schedule-s2-resume"));
    assert_labelled(&rt);
    assert_touch(&rt);
}

#[test]
fn pause_resume_and_run_now_are_sent_once_and_run_now_is_felt() {
    let (mut state, platform) = signed_in(COMPACT);
    let scene = scenes::schedules();
    state.routes.reset(Screen::Schedules);
    state.schedules = scene.schedules;
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "schedule-s1-pause");
    tap(&mut rt, "schedule-s2-resume");
    tap(&mut rt, "schedule-s1-run");
    let sent = &rt.state.sent;
    assert!(sent.contains(&Intent::PauseSchedule("s1".to_owned())));
    assert!(sent.contains(&Intent::ResumeSchedule("s2".to_owned())));
    assert!(sent.contains(&Intent::RunScheduleNow("s1".to_owned())));
    assert_eq!(platform.haptics(), vec![HapticKind::Commit]);
    rt.update(|s, _| s.schedules.rows[0].changing = true);
    rt.frame(1.0 / 60.0);
    let before = rt.state.sent.len();
    tap(&mut rt, "schedule-s1-run");
    assert_eq!(
        rt.state.sent.len(),
        before,
        "a change in flight is not sent again"
    );
}

#[test]
fn the_form_creates_a_schedule_once_and_is_felt() {
    let (mut state, platform) = signed_in(COMPACT);
    state.chat.agents = vec!["builder".to_owned(), "writer".to_owned()];
    state.routes.reset(Screen::Schedules);
    state.schedules.phase = ListPhase::Empty;
    let mut rt = run(state, COMPACT, false);
    assert!(has(&rt, "empty"), "an empty list is one line");
    tap(&mut rt, "new-schedule");
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::NewSchedule);
    assert_eq!(Screen::NewSchedule.key(), "screen-new-schedule");
    assert!(has(&rt, "schedule-create") && has(&rt, "schedule-agent-writer"));
    tap(&mut rt, "schedule-agent-writer");
    rt.update(|s, _| {
        s.schedule_draft.name = TextEdit::new("Nightly check");
        s.schedule_draft.prompt = TextEdit::new("Check the dependencies");
        s.schedule_draft.cron = TextEdit::new("0 6 * * *");
    });
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "schedule-create");
    let create = Intent::CreateSchedule {
        name: "Nightly check".to_owned(),
        agent: "writer".to_owned(),
        prompt: "Check the dependencies".to_owned(),
        cron: "0 6 * * *".to_owned(),
    };
    assert!(rt.state.sent.contains(&create));
    assert_eq!(platform.haptics(), vec![HapticKind::Commit]);
    let before = rt.state.sent.len();
    tap(&mut rt, "schedule-create");
    assert_eq!(
        rt.state.sent.len(),
        before,
        "a create in flight is not sent again"
    );
    assert!(rt.state.back(), "back pops the form's page");
    assert_eq!(rt.state.routes.top(), &Screen::Schedules);
    rt.update(|s, _| s.open_schedule_form());
    assert_eq!(
        rt.state.schedule_draft.name.text, "Nightly check",
        "the draft is kept for the next visit"
    );
}

#[test]
fn a_saved_create_pops_back_to_the_list_that_says_so() {
    let (mut state, _) = signed_in(COMPACT);
    state.chat.agents = vec!["builder".to_owned()];
    state.routes.reset(Screen::Schedules);
    state.open_schedule_form();
    state.schedule_draft.name = TextEdit::new("Nightly check");
    state.schedule_draft.sent = true;
    let id = ScheduledJobId::try_new(ID).expect("a schedule id");
    let snapshot = RunSchedulesSnapshot {
        phase: FeaturePhase::Content,
        schedules: vec![summary(ScheduleState::Active)],
        changing: Vec::new(),
        last_change: Some(ScheduleOutcome::Saved { schedule: id }),
        refreshed_at: None,
    };
    bind::apply(&mut state, Update::Schedules(snapshot));
    assert_eq!(state.routes.top(), &Screen::Schedules);
    assert!(
        state.schedule_draft.name.text.is_empty(),
        "a saved form is cleared"
    );
    let rt = run(state, COMPACT, false);
    assert!(words(&rt).contains("Nightly check is saved."));
}

#[test]
fn a_refused_create_is_said_on_the_form_over_the_kept_draft() {
    let mut state = scenes::new_schedule();
    state.schedules.note = Some(ScheduleNote::Refused {
        why: "A limit of the instance refused this.".to_owned(),
        create: true,
    });
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "schedule-refused") && has(&rt, "schedule-create"));
    let hint = words(&rt);
    assert!(hint.contains("Weekdays at 09:00 UTC"), "{hint}");
}

#[test]
fn what_the_last_change_came_to_is_shown() {
    let mut rt = run(scenes::schedules(), COMPACT, false);
    assert!(has(&rt, "schedule-fired"));
    rt.update(|s, _| {
        s.schedules.note = Some(ScheduleNote::Saved {
            name: "Weekly report".to_owned(),
        });
    });
    rt.frame(1.0 / 60.0);
    assert!(words(&rt).contains("Weekly report is saved."));
    rt.update(|s, _| {
        s.schedules.note = Some(ScheduleNote::Refused {
            why: "A limit of the instance refused this.".to_owned(),
            create: false,
        });
    });
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "schedule-refused"));
}

#[test]
fn stale_schedules_keep_their_rows_with_a_refresh() {
    let mut state = scenes::schedules();
    state.schedules.phase = ListPhase::Stale {
        since: minutes_ago(10),
        why: "The instance could not be reached.".to_owned(),
    };
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "stale") && has(&rt, "schedule-s1"));
    let outdated = words(&rt);
    assert!(outdated.contains("Shown from 10 min ago"), "{outdated}");
}

fn summary(state: ScheduleState) -> ScheduleSummary {
    ScheduleSummary {
        id: ScheduledJobId::try_new(ID).expect("a schedule id"),
        name: "Nightly check".to_owned(),
        agent: AgentName::try_new("builder").expect("an agent name"),
        workspace: WorkspaceSource::None,
        cadence: ScheduleCadence {
            cron: "0 6 * * *".to_owned(),
        },
        state,
        next_fire_at: Some(now() + TimeDelta::hours(21)),
        last_fired_at: None,
        created_at: minutes_ago(60),
    }
}

#[test]
fn the_binding_reads_state_changes_in_flight_and_the_last_change() {
    let id = ScheduledJobId::try_new(ID).expect("a schedule id");
    let snapshot = RunSchedulesSnapshot {
        phase: FeaturePhase::Content,
        schedules: vec![summary(ScheduleState::Paused {
            reason: SchedulePauseReason::ByOwner,
        })],
        changing: vec![Some(id.clone()), None],
        last_change: Some(ScheduleOutcome::Refused {
            schedule: Some(id),
            fault: FeatureFault::PolicyDenied,
        }),
        refreshed_at: None,
    };
    let model = schedules(&snapshot);
    assert_eq!(model.phase, ListPhase::Content);
    assert!(model.creating, "a None in changing is a create in flight");
    let row = &model.rows[0];
    assert!(row.changing);
    assert_eq!(row.paused.as_deref(), Some("Paused"));
    assert_eq!(row.agent, "builder");
    assert_eq!(row.every, "Every day at 06:00 UTC");
    assert!(matches!(
        model.note,
        Some(ScheduleNote::Refused { create: false, .. })
    ));
}
