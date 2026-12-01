// The schedules: rows with their cadence in words, the next run and the
// pause; pause, resume and run now sent once and held in flight; the create
// form; the list's loading, empty and failed states; and the bindings from
// the client's snapshot.

use chrono::TimeDelta;
use systemprompt_identifiers::{AgentName, ScheduledJobId};
use systemprompt_mobile::{FeatureFault, FeaturePhase, RunSchedulesSnapshot, ScheduleOutcome};
use systemprompt_models::sessions::{
    ScheduleCadence, SchedulePauseReason, ScheduleState, ScheduleSummary, WorkspaceSource,
};
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::live::Update;
use systemprompt_ui_phone::model::{Cadence, ListPhase, NewSchedule};
use systemprompt_ui_phone::{Destination, HapticKind, Intent, Screen, bind};

use crate::scenes;

// Tall enough that the whole open form is on screen to be tapped.
const TALL: (f32, f32) = (390.0, 2400.0);
const S1: &str = "0b6f2b8e-3c1d-4e5f-8a9b-0c1d2e3f4a5b";
const S2: &str = "1c7a3d9f-4e2b-4f60-9b0c-1d2e3f4a5b6c";
const S3: &str = "2d8b4eaf-5f3c-4071-8c1d-2e3f4a5b6c7d";
use crate::support::{
    COMPACT, assert_labelled, assert_touch, find, has, now, run, settle, signed_in, tap, words,
};

#[test]
fn rows_read_their_cadence_next_run_and_pause() {
    let rt = run(scenes::schedules(), COMPACT, false);
    let label = find(&rt, "schedule-s1").label.unwrap_or_default();
    assert!(
        label.contains("Weekdays at 09:00 UTC")
            && label.contains("builder")
            && label.contains("next run 30 Nov 2026, 12:00 UTC"),
        "{label}"
    );
    assert!(words(&rt).contains("in 3 h"));
    let paused = find(&rt, "schedule-s2").label.unwrap_or_default();
    assert!(paused.contains("Paused"), "{paused}");
    assert!(has(&rt, "pause-s1") && has(&rt, "resume-s2") && has(&rt, "run-now-s1"));
}

#[test]
fn pause_resume_and_run_now_are_sent() {
    let mut rt = run(scenes::schedules(), COMPACT, false);
    tap(&mut rt, "pause-s1");
    tap(&mut rt, "resume-s2");
    tap(&mut rt, "run-now-s1");
    assert_eq!(
        rt.state.sent,
        vec![
            Intent::PauseSchedule("s1".to_owned()),
            Intent::ResumeSchedule("s2".to_owned()),
            Intent::RunSchedule("s1".to_owned()),
        ]
    );
}

#[test]
fn a_change_in_flight_is_not_sent_again() {
    let mut state = scenes::schedules();
    state.schedules.rows[0].changing = true;
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "pause-s1");
    tap(&mut rt, "run-now-s1");
    assert!(rt.state.sent.is_empty(), "{:?}", rt.state.sent);
}

#[test]
fn the_form_creates_a_schedule_with_what_was_chosen() {
    let mut rt = run(scenes::schedules(), TALL, false);
    assert!(!has(&rt, "schedule-name"));
    tap(&mut rt, "schedule-new");
    settle(&mut rt);
    assert!(has(&rt, "schedule-name") && has(&rt, "schedule-prompt"));
    assert!(!find(&rt, "schedule-create").focusable, "nothing typed yet");
    rt.update(|s, _| {
        s.schedule_form.name = TextEdit::new("Weekly report");
        s.schedule_form.prompt = TextEdit::new("Summarise the week");
    });
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "schedule-agent-writer");
    tap(&mut rt, "cadence-weekly");
    assert_eq!(find(&rt, "cadence-weekly").role, "radio");
    assert_eq!(rt.state.schedule_form.cadence, Cadence::Weekly);
    tap(&mut rt, "schedule-create");
    assert_eq!(
        rt.state.sent,
        vec![Intent::CreateSchedule(NewSchedule {
            name: "Weekly report".to_owned(),
            agent: "writer".to_owned(),
            prompt: "Summarise the week".to_owned(),
            cron: "0 0 9 * * 1".to_owned(),
        })]
    );
    assert!(
        rt.state.schedule_form.open,
        "the form waits for the instance"
    );
}

#[test]
fn back_closes_the_form_first() {
    let mut state = scenes::schedule_form();
    assert!(state.back());
    assert!(!state.schedule_form.open);
    assert_eq!(state.schedule_form.name.text, "");
}

#[test]
fn choosing_schedules_reads_them_and_the_states_draw() {
    let (mut state, _) = signed_in(COMPACT);
    state.go(Destination::Schedules);
    assert_eq!(state.routes.top(), &Screen::Schedules);
    assert_eq!(state.outbox, vec![Intent::Refresh(Screen::Schedules)]);
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "skeleton"), "loading draws the skeleton");
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Schedules);
    state.schedules.phase = ListPhase::Empty;
    let rt = run(state, COMPACT, false);
    assert!(words(&rt).contains("No schedules yet."));
    assert!(
        has(&rt, "schedule-new"),
        "an empty list still offers a new one"
    );
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Schedules);
    state.schedules.phase = ListPhase::Error {
        cause: "The instance answered with an error (500). Try again.".to_owned(),
        offline: false,
    };
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "error") && !has(&rt, "schedule-new"));
}

#[test]
fn every_schedules_control_is_labelled_and_touch_sized() {
    for dark in [false, true] {
        for scene in [scenes::schedules, scenes::schedule_form] {
            let mut rt = run(scene(), COMPACT, dark);
            settle(&mut rt);
            assert_labelled(&rt);
            assert_touch(&rt);
        }
    }
}

fn summary(id: &str, state: ScheduleState) -> ScheduleSummary {
    ScheduleSummary {
        id: ScheduledJobId::try_new(id).expect("a schedule id"),
        name: "Morning triage".to_owned(),
        agent: AgentName::try_new("builder").expect("an agent name"),
        workspace: WorkspaceSource::None,
        cadence: ScheduleCadence {
            cron: "0 30 8 * * 1-5".to_owned(),
        },
        state,
        next_fire_at: Some(now() + TimeDelta::hours(1)),
        last_fired_at: None,
        created_at: now(),
    }
}

fn snapshot(
    changing: Vec<Option<ScheduledJobId>>,
    last: Option<ScheduleOutcome>,
) -> RunSchedulesSnapshot {
    RunSchedulesSnapshot {
        phase: FeaturePhase::Content,
        schedules: vec![
            summary(S1, ScheduleState::Active),
            summary(
                S2,
                ScheduleState::Paused {
                    reason: SchedulePauseReason::RepeatedFailure,
                },
            ),
        ],
        changing,
        last_change: last,
        refreshed_at: None,
    }
}

#[test]
fn a_snapshot_reads_as_rows_in_words() {
    let s1 = ScheduledJobId::try_new(S1).expect("a schedule id");
    let model = bind::schedules(&snapshot(
        vec![Some(s1.clone()), None],
        Some(ScheduleOutcome::Refused {
            schedule: Some(s1),
            fault: FeatureFault::PolicyDenied,
        }),
    ));
    assert_eq!(model.phase, ListPhase::Content);
    assert_eq!(model.rows[0].cadence, "Weekdays at 08:30 UTC");
    assert!(model.rows[0].changing && !model.rows[1].changing);
    assert_eq!(
        model.rows[1].paused.as_deref(),
        Some("Paused after failing repeatedly")
    );
    assert!(model.creating, "a None in changing is a create in flight");
    assert!(
        model
            .fault
            .as_deref()
            .is_some_and(|why| why.contains("policy"))
    );
}

#[test]
fn a_saved_create_closes_the_form() {
    let mut state = scenes::schedule_form();
    state.schedules.creating = true;
    let saved = ScheduleOutcome::Saved {
        schedule: ScheduledJobId::try_new(S3).expect("a schedule id"),
    };
    bind::apply(
        &mut state,
        Update::Schedules(snapshot(Vec::new(), Some(saved))),
    );
    assert!(!state.schedule_form.open);
    assert!(
        state
            .announcements
            .contains(&"Schedule created.".to_owned())
    );
}

#[test]
fn a_refusal_plays_the_refused_haptic_once() {
    let (mut state, platform) = signed_in(COMPACT);
    let refused = || {
        Update::Schedules(snapshot(
            Vec::new(),
            Some(ScheduleOutcome::Refused {
                schedule: None,
                fault: FeatureFault::PolicyDenied,
            }),
        ))
    };
    bind::apply(&mut state, refused());
    bind::apply(&mut state, refused());
    assert_eq!(platform.haptics(), vec![HapticKind::Refused]);
}
