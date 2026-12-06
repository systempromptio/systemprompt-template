//! The gaps the join left, closed: a run press with no instance applied is
//! named as not connected and retried; the runs panel is scoped by routine
//! id and a routine gone from the store lists none; Move to this computer
//! goes to the store; a plan's decision is read, asked in the dock and
//! answered into its file, and running is drawn as not offered.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use chrono::{DateTime, TimeZone, Utc};
use serde_json::{Map, Value};
use systemprompt_device_members::routines::config::RoutinesConfig;
use systemprompt_device_members::routines::farm::{FakeFarm, FarmClient, FarmLaunch};
use systemprompt_device_members::routines::plans::{DecisionStatus, PlanFront, PlanLevel};
use systemprompt_device_members::routines::{read_decisions, write_plan_front};
use systemprompt_routines::model::{DeviceId, RoutineId, RunId};
use systemprompt_routines::store::{DeviceOwner, LocalEdit, StoredRoutines};
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::plans::{PlanAnswerState, PlanDockIntent, PlansPanelIntent};
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::runs::{RunAction, RunViewIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::Effect;
use super::super::scheduled::plans::{PlansDesk, PlansEffect, PlansEvent, PlansFault, carry_with};
use super::super::scheduled::runs::{RunsDesk, RunsEffect, RunsEvent, RunsRoutine, RunsService};
use super::super::scheduled::{ScheduledEffect, ScheduledEvent, ScheduledHostWords, intent};
use super::signed_in;

fn clock() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 2, 9, 0, 0)
        .single()
        .unwrap_or_else(|| panic!("a fixed instant"))
}

fn run_id(text: &str) -> RunId {
    RunId::try_new(text).unwrap_or_else(|e| panic!("{e}"))
}

fn routine_id(text: &str) -> RoutineId {
    RoutineId::try_new(text).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_read_with_no_instance_is_named_not_connected_and_retried() {
    let mut desk = RunsDesk::default();
    let id = run_id("task-1");
    assert!(matches!(
        desk.open_run(id.clone())[..],
        [RunsEffect::Read(_)]
    ));
    desk.on_event(RunsEvent::NotConnected(None), clock());
    let said = ScheduledHostWords::NotConnected.text(Locale::En).to_owned();
    assert_eq!(
        desk.view.load,
        PageLoad::Failed {
            cause: said.clone()
        }
    );
    let retried = desk.on_view(RunViewIntent::Retry);
    assert!(matches!(&retried[..], [RunsEffect::Read(again)] if *again == id));
    desk.view.busy = Some(RunAction::Cancel);
    desk.on_event(RunsEvent::NotConnected(Some(RunAction::Cancel)), clock());
    assert_eq!(desk.view.busy, None);
    assert_eq!(desk.view.fault, Some(said));
}

async fn launch(client: &FarmClient, routine: &str) -> RunId {
    let mut context = Map::new();
    context.insert("routineId".to_owned(), Value::from(routine));
    let launch = FarmLaunch {
        prompt: Some("Summarise the inbox".to_owned()),
        origin_context: Some(context),
        ..FarmLaunch::default()
    };
    client
        .launch(&launch)
        .await
        .unwrap_or_else(|e| panic!("{e}"))
        .task_id
}

fn store_with(id: &str) -> StoredRoutines {
    serde_json::from_value(serde_json::json!({
        "routines": [{
            "id": id, "updated": 0,
            "definition": {
                "name": "Morning digest", "enabled": true, "options": {},
                "instructions": { "kind": "prompt", "text": "Summarise the inbox" }
            }
        }],
        "runs": []
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_runs_panel_is_scoped_by_routine_id_and_a_gone_routine_lists_none() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    runtime.block_on(async {
        let farm = Arc::new(FakeFarm::new(clock()));
        let client = FarmClient::new(Arc::<FakeFarm>::clone(&farm));
        let service = RunsService::new(client.clone(), clock());
        let mine = launch(&client, "rtn_morning").await;
        launch(&client, "rtn_other").await;
        let mut desk = RunsDesk::default();
        let polled = service.carry(RunsEffect::Poll).await;
        desk.on_event(polled.unwrap_or_else(|| panic!("a poll")), clock());
        assert_eq!(desk.panel.runs.len(), 2);
        let store = store_with("rtn_morning");
        let scoped = RunsRoutine::of(Some(&store), routine_id("rtn_morning"));
        desk.show_routine(Some(scoped), clock());
        assert_eq!(desk.panel.runs.len(), 1);
        assert_eq!(desk.panel.runs[0].key, RowRef(mine.to_string()));
        let gone = RunsRoutine::of(Some(&store), routine_id("rtn_gone"));
        desk.show_routine(Some(gone), clock());
        assert_eq!(desk.panel.runs, Vec::new());
    });
}

#[test]
fn move_to_this_computer_goes_to_the_store() {
    let mut app = signed_in();
    let mut store = store_with("rtn_morning");
    let elsewhere = DeviceOwner {
        device: DeviceId::try_new("b".repeat(32)).unwrap_or_else(|e| panic!("{e}")),
        name: "Laptop".to_owned(),
    };
    store.routines[0].owner = Some(Some(elsewhere));
    let here = DeviceOwner {
        device: DeviceId::try_new("a".repeat(32)).unwrap_or_else(|e| panic!("{e}")),
        name: "Desk".to_owned(),
    };
    app.scheduled_source.here = Some(here.clone());
    super::super::scheduled::on_event(&mut app, ScheduledEvent::Read(Box::new(store)));
    assert!(app.scheduled.shown()[0].elsewhere);
    intent(
        &mut app,
        ScheduledIntent::MoveHere(RowRef("rtn_morning".to_owned())),
    );
    let moved = app.take_effects().into_iter().any(|e| {
        matches!(
            e,
            Effect::Scheduled(ScheduledEffect::Edit { edit, .. })
                if *edit == LocalEdit::MoveHere { id: routine_id("rtn_morning"), owner: here.clone() }
        )
    });
    assert!(moved);
}

struct Work(PathBuf);

impl Drop for Work {
    fn drop(&mut self) {
        // Why: discard-ok: a temporary folder left behind harms no test.
        let _gone = fs::remove_dir_all(&self.0);
    }
}

fn write(path: PathBuf, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("{e}"));
    }
    fs::write(path, text).unwrap_or_else(|e| panic!("{e}"));
}

fn plan_with_decision() -> (Work, PathBuf) {
    let root = std::env::temp_dir().join(format!("plans-{}", uuid::Uuid::new_v4()));
    let dir = root
        .join(RoutinesConfig::dynwork().plans_dir)
        .join("2026-12-release");
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let front = PlanFront {
        id: "2026-12-release".to_owned(),
        title: "Ship the release".to_owned(),
        conversation: "ses_1".to_owned(),
        level: PlanLevel::Medio,
        created: "2026-12-02T09:00:00Z".to_owned(),
        created_by: "ai".to_owned(),
        activated: Some("2026-12-02T09:05:00Z".to_owned()),
        activated_by: Some("user".to_owned()),
        paused: None,
        cancelled: None,
    };
    write_plan_front(&dir, &front, "The plan.\n").unwrap_or_else(|e| panic!("{e}"));
    write(dir.join("goal.md"), "Ship 1.0");
    write(
        dir.join("phases/01-build/phase.md"),
        "---\ntitle: Build it\nexecutor: here\n---\n",
    );
    write(
        dir.join("decisions/001-channel.md"),
        "---\nid: 1\nstatus: pending\nquestion: Which channel?\noptions:\n  - label: Stable\n  - label: Beta\n---\n\nWhy it matters.\n",
    );
    (Work(root), dir)
}

fn apply(desk: &mut PlansDesk, effects: Vec<PlansEffect>) {
    for effect in effects {
        desk.on_event(carry_with(effect, None));
    }
}

#[test]
fn a_decision_is_asked_in_the_dock_and_answered_into_its_file() {
    let (held, dir) = plan_with_decision();
    let mut desk = PlansDesk::default();
    let listed = desk.show(held.0.clone());
    apply(&mut desk, listed);
    assert_eq!(desk.panel.plans[0].to_decide, 1);
    let asked = desk
        .dock
        .current
        .clone()
        .unwrap_or_else(|| panic!("the dock asks"));
    assert_eq!(asked.question, "Which channel?");
    assert_eq!(asked.options.len(), 2);
    let answered = desk.on_dock(PlanDockIntent::Pick(1));
    assert_eq!(answered.len(), 1);
    apply(&mut desk, answered);
    assert!(desk.dock.current.is_none());
    let files = read_decisions(&dir);
    assert_eq!(files[0].front.status, DecisionStatus::Answered);
    assert_eq!(files[0].front.answer.as_deref(), Some("Beta"));
    assert_eq!(files[0].body.trim(), "Why it matters.");
}

#[test]
fn running_a_plan_is_drawn_as_not_offered_and_changes_nothing() {
    let (held, _dir) = plan_with_decision();
    let mut desk = PlansDesk::default();
    let listed = desk.show(held.0.clone());
    apply(&mut desk, listed);
    assert!(!desk.panel.runner);
    assert!(PlansPanelIntent::RunAll.needs_runner());
    assert!(!PlansPanelIntent::MarkDone(RowRef("01-build".to_owned())).needs_runner());
    desk.on_panel(PlansPanelIntent::Open(RowRef("2026-12-release".to_owned())));
    assert_eq!(desk.on_panel(PlansPanelIntent::RunAll), Vec::new());
    let marked = desk.on_panel(PlansPanelIntent::MarkDone(RowRef("01-build".to_owned())));
    assert_eq!(marked.len(), 1);
    apply(&mut desk, marked);
    let detail = desk.panel.open.clone().unwrap_or_else(|| panic!("open"));
    assert!(detail.steps[0].status.ended());
}

#[test]
fn a_failed_answer_keeps_the_text_and_try_again_sends_it_again() {
    let (held, dir) = plan_with_decision();
    let mut desk = PlansDesk::default();
    let listed = desk.show(held.0.clone());
    apply(&mut desk, listed);
    desk.own.text = "Stable, then Beta".to_owned();
    assert_eq!(desk.on_dock(PlanDockIntent::Send).len(), 1);
    let full = std::io::Error::other("disk full");
    desk.on_event(PlansEvent::Changed(Err(Arc::new(PlansFault::Io(full)))));
    assert!(matches!(desk.dock.answer, PlanAnswerState::Failed { .. }));
    assert_eq!(desk.own.text, "Stable, then Beta", "the text is kept");
    let again = desk.on_dock(PlanDockIntent::Retry);
    assert_eq!(again.len(), 1, "Try again sends the same answer");
    apply(&mut desk, again);
    let files = read_decisions(&dir);
    assert_eq!(files[0].front.answer.as_deref(), Some("Stable, then Beta"));
}

#[test]
fn an_answer_to_a_decision_answered_elsewhere_is_refused_as_stale() {
    let (held, dir) = plan_with_decision();
    let mut desk = PlansDesk::default();
    let listed = desk.show(held.0.clone());
    apply(&mut desk, listed);
    write(
        dir.join("decisions/001-channel.md"),
        "---\nid: 1\nstatus: answered\nquestion: Which channel?\nanswer: Stable\noptions:\n  - label: Stable\n  - label: Beta\n---\n\nWhy it matters.\n",
    );
    let sent = desk.on_dock(PlanDockIntent::Pick(1));
    assert_eq!(sent.len(), 1);
    apply(&mut desk, sent);
    assert_eq!(desk.dock.answer, PlanAnswerState::Stale);
    let files = read_decisions(&dir);
    assert_eq!(
        files[0].front.answer.as_deref(),
        Some("Stable"),
        "nothing is overwritten"
    );
}
