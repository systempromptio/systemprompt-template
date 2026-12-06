//! The plans panel driving the plan runner: a Run press from the window
//! reaches the runner once (a second press while it runs is ignored), a
//! retry carries the model picked, Ask for changes sends the text, a change
//! the runner makes redraws the panel, a press with no runner is answered
//! Withheld, and the Changes tab lists each phase's files and opens its
//! result.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use systemprompt_device_members::routines::config::RoutinesConfig;
use systemprompt_device_members::routines::plans::{PlanFront, PlanLevel};
use systemprompt_device_members::routines::write_plan_front;
use systemprompt_plans_runner::PlansError;
use systemprompt_traits::OwnedTask;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::plans::{PlanModel, PlanStepStatus, PlansPanelIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::Effect;
use super::super::scheduled::desks::{self, DesksEffect};
use super::super::scheduled::plans::{
    PlanNews, PlanRunMode, PlanRunner, PlanWake, PlansDesk, PlansEffect, PlansEvent, carry_with,
    read_plan,
};
use super::signed_in;

#[derive(Default)]
struct FakeRunner {
    calls: Mutex<Vec<String>>,
    wakes: Mutex<Vec<PlanWake>>,
}

impl FakeRunner {
    fn said(&self) -> Vec<String> {
        self.calls.lock().map(|c| c.clone()).unwrap_or_default()
    }

    fn note(&self, call: String) {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push(call);
        }
    }

    fn wake(&self, dir: &Path) {
        if let Ok(wakes) = self.wakes.lock() {
            for wake in wakes.iter() {
                wake(PlanNews::Moved(dir.to_path_buf()));
            }
        }
    }
}

impl PlanRunner for FakeRunner {
    fn run(&self, _dir: &Path, mode: &PlanRunMode) -> Result<(), PlansError> {
        self.note(format!("run {mode:?}"));
        Ok(())
    }

    fn retry(&self, _dir: &Path, phase: &str, model: Option<&str>) -> Result<(), PlansError> {
        self.note(format!("retry {phase} {}", model.unwrap_or("-")));
        Ok(())
    }

    fn revise(&self, _dir: &Path, text: &str) -> Result<(), PlansError> {
        self.note(format!("revise {text}"));
        Ok(())
    }

    fn changes(&self, wake: PlanWake) -> OwnedTask<()> {
        if let Ok(mut wakes) = self.wakes.lock() {
            wakes.push(wake);
        }
        OwnedTask::spawn("fake plans changes", std::future::pending())
    }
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

const PLAN: &str = "2026-12-export";

fn active_plan() -> (Work, PathBuf) {
    let root = std::env::temp_dir().join(format!("plans-host-{}", uuid::Uuid::new_v4()));
    let dir = root.join(RoutinesConfig::dynwork().plans_dir).join(PLAN);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let front = PlanFront {
        id: PLAN.to_owned(),
        title: "Export as CSV".to_owned(),
        conversation: "ses_1".to_owned(),
        level: PlanLevel::Simple,
        created: "2026-12-02T09:00:00Z".to_owned(),
        created_by: "ai".to_owned(),
        activated: Some("2026-12-02T09:05:00Z".to_owned()),
        activated_by: Some("user".to_owned()),
        paused: None,
        cancelled: None,
    };
    write_plan_front(&dir, &front, "The plan.\n").unwrap_or_else(|e| panic!("{e}"));
    write(dir.join("goal.md"), "Export every report");
    write(
        dir.join("phases/01-build/phase.md"),
        "---\ntitle: Build it\nexecutor: haiku\nstatus: done\nstarted: 2026-12-02T10:00:00Z\nended: 2026-12-02T10:31:10Z\nfiles:\n  - path: src/export.rs\n    add: 12\n    del: 3\n  - path: README.md\n---\n",
    );
    write(dir.join("phases/01-build/result.md"), "Wrote the exporter.");
    write(
        dir.join("phases/02-check/phase.md"),
        "---\ntitle: Check it\nexecutor: opus\nstatus: blocked\n---\n",
    );
    (Work(root), dir)
}

fn opened(work: &Path, runner: bool) -> PlansDesk {
    let mut desk = PlansDesk::default();
    desk.panel.runner = runner;
    for effect in desk.show(work.to_path_buf()) {
        desk.on_event(carry_with(effect, None));
    }
    desk.on_panel(PlansPanelIntent::Open(RowRef(PLAN.to_owned())));
    desk
}

#[test]
fn a_run_press_reaches_the_runner_once_and_a_change_redraws_the_panel() {
    let (held, dir) = active_plan();
    let runner = Arc::new(FakeRunner::default());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    let _entered = runtime.enter();
    let moved: Arc<Mutex<Vec<PlanNews>>> = Arc::default();
    let seen = Arc::clone(&moved);
    let _follower = runner.changes(Box::new(move |news| {
        if let Ok(mut all) = seen.lock() {
            all.push(news);
        }
    }));
    let mut desk = opened(&held.0, true);
    let effects = desk.on_panel(PlansPanelIntent::RunAll);
    assert_eq!(effects.len(), 1);
    assert_eq!(desk.panel.pressing, Some(PlansPanelIntent::RunAll));
    assert!(
        desk.on_panel(PlansPanelIntent::RunNext).is_empty(),
        "a second press waits for the first"
    );
    for effect in effects {
        let runner: &dyn PlanRunner = runner.as_ref();
        desk.on_event(carry_with(effect, Some(runner)));
    }
    assert_eq!(runner.said(), vec!["run All".to_owned()]);
    assert_eq!(desk.panel.pressing, None);
    write(
        dir.join("phases/02-check/phase.md"),
        "---\ntitle: Check it\nexecutor: opus\nstatus: running\n---\n",
    );
    runner.wake(&dir);
    let woken = moved.lock().map(|m| m.clone()).unwrap_or_default();
    assert_eq!(woken, vec![PlanNews::Moved(dir.clone())]);
    let read = read_plan(&dir).unwrap_or_else(|e| panic!("{e}"));
    desk.on_event(PlansEvent::Moved(Box::new(read)));
    let open = desk.panel.open.clone().unwrap_or_else(|| panic!("open"));
    assert_eq!(open.steps[1].status, PlanStepStatus::Running);
}

#[test]
fn a_run_press_in_the_window_goes_to_the_plans_runner() {
    let (held, _dir) = active_plan();
    let mut app = signed_in();
    app.desks.plans = opened(&held.0, true);
    desks::plans_panel(&mut app, PlansPanelIntent::RunNext);
    let sent = app.take_effects().into_iter().any(|effect| {
        matches!(
            effect,
            Effect::Desks(DesksEffect::Plans(PlansEffect::Run {
                mode: PlanRunMode::Next,
                ..
            }))
        )
    });
    assert!(sent, "the window hands the run to the runner");
}

#[test]
fn a_retry_carries_the_model_picked_and_revise_sends_the_text() {
    let (held, _dir) = active_plan();
    let runner = FakeRunner::default();
    let mut desk = opened(&held.0, true);
    let phase = RowRef("02-check".to_owned());
    let go = |desk: &mut PlansDesk, intent| {
        for effect in desk.on_panel(intent) {
            let runner: &dyn PlanRunner = &runner;
            desk.on_event(carry_with(effect, Some(runner)));
        }
    };
    go(&mut desk, PlansPanelIntent::RetryStep(phase.clone()));
    go(
        &mut desk,
        PlansPanelIntent::PickModel(phase.clone(), PlanModel::Haiku),
    );
    go(&mut desk, PlansPanelIntent::RetryStep(phase));
    go(&mut desk, PlansPanelIntent::Revise);
    assert!(desk.panel.revising);
    desk.revise = TextEdit::default();
    desk.revise.text = "Split the check in two".to_owned();
    go(&mut desk, PlansPanelIntent::ReviseSend);
    assert!(
        !desk.panel.revising,
        "the field closes once the runner takes it"
    );
    assert_eq!(
        runner.said(),
        vec![
            "retry 02-check opus".to_owned(),
            "retry 02-check haiku".to_owned(),
            "revise Split the check in two".to_owned(),
        ]
    );
}

#[test]
fn with_no_runner_a_run_is_withheld_and_says_why() {
    let (held, _dir) = active_plan();
    let mut desk = opened(&held.0, false);
    assert_eq!(desk.on_panel(PlansPanelIntent::RunAll).len(), 0);
    assert!(desk.panel.withheld);
    assert!(desk.panel.pressing.is_none(), "nothing is busy");
}

#[test]
fn the_changes_tab_lists_each_phase_files_and_opens_its_result() {
    let (held, _dir) = active_plan();
    let mut desk = opened(&held.0, false);
    let open = desk.panel.open.clone().unwrap_or_else(|| panic!("open"));
    let built = &open.changes[0];
    assert_eq!(built.files.len(), 2);
    assert_eq!(
        (built.files[0].added, built.files[0].removed),
        (Some(12), Some(3))
    );
    assert_eq!(built.files[1].added, None);
    assert_eq!(built.result.as_deref(), Some("Wrote the exporter."));
    assert_eq!(open.steps[0].minutes, Some(31));
    let name = RowRef("phases/01-build/result.md".to_owned());
    let effects = desk.on_panel(PlansPanelIntent::View(name.clone()));
    for effect in effects {
        desk.on_event(carry_with(effect, None));
    }
    let viewer = desk
        .panel
        .viewer
        .clone()
        .unwrap_or_else(|| panic!("viewer"));
    assert_eq!(viewer.name, name);
    assert_eq!(viewer.text.as_deref(), Some("Wrote the exporter."));
    let climb = desk.on_panel(PlansPanelIntent::View(RowRef("../../secret".to_owned())));
    for effect in climb {
        desk.on_event(carry_with(effect, None));
    }
    let viewer = desk
        .panel
        .viewer
        .clone()
        .unwrap_or_else(|| panic!("viewer"));
    assert_eq!(viewer.text, None, "a path out of the plan is not read");
}
