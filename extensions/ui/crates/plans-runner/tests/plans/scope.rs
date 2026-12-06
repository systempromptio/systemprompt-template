use std::fs;
use std::time::Duration;

use systemprompt_device_members::routines::plans::{Executor, PhaseStatus};
use systemprompt_plans_runner::handle::{ChangeKind, PlanRunMode, PlanRunScope};
use systemprompt_plans_runner::runner::load_runs;
use systemprompt_plans_runner::store::{ACTIVITY_FILE, PlanLocks, read_plan, write_phase};

use super::runner::{Fake, rig, until};
use super::support::{command, phase, plan};

fn two_phases(project: &std::path::Path) -> std::path::PathBuf {
    let dir = plan(project, "Two steps");
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Sonnet, Some(command("true", None))),
        "first",
    )
    .unwrap();
    let mut second = phase(Executor::Haiku, Some(command("true", None)));
    second.depends = vec!["01".to_owned()];
    write_phase(&PlanLocks::default(), &dir, "02-b", &second, "second").unwrap();
    dir
}

fn statuses(dir: &std::path::Path) -> Vec<PhaseStatus> {
    read_plan(dir)
        .unwrap()
        .phases
        .iter()
        .map(systemprompt_plans_runner::store::Phase::status)
        .collect()
}

#[tokio::test]
async fn next_phase_runs_one_phase_and_stops() {
    let fake = Fake::new(false, "did it\nPHASE COMPLETE");
    let rig = rig(&fake);
    let project = tempfile::tempdir().unwrap();
    let dir = two_phases(project.path());
    rig.handle.activate(&dir, "user").unwrap();
    let mut changes = rig.handle.changes();
    rig.handle
        .run_scoped(&dir, PlanRunMode::Local, PlanRunScope::NextPhase, None)
        .await
        .unwrap();
    let stepped = until(&mut changes, |change| change.kind == ChangeKind::Stepped).await;
    assert_eq!(stepped.phase.as_deref(), Some("01-a"));
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(statuses(&dir), [PhaseStatus::Done, PhaseStatus::Pending]);
    assert_eq!(fake.starts.lock().unwrap().len(), 1);
    assert_eq!(load_runs(rig.state.path()).unwrap().plans.len(), 0);
    let activity = fs::read_to_string(dir.join(ACTIVITY_FILE)).unwrap();
    assert!(activity.contains("plan.stepped"));
    rig.cancel.cancel();
}

#[tokio::test]
async fn run_all_runs_every_phase() {
    let fake = Fake::new(false, "did it\nPHASE COMPLETE");
    let rig = rig(&fake);
    let project = tempfile::tempdir().unwrap();
    let dir = two_phases(project.path());
    rig.handle.activate(&dir, "user").unwrap();
    let mut changes = rig.handle.changes();
    rig.handle
        .run_scoped(&dir, PlanRunMode::Local, PlanRunScope::All, None)
        .await
        .unwrap();
    until(&mut changes, |change| change.kind == ChangeKind::Ended).await;
    assert_eq!(statuses(&dir), [PhaseStatus::Done, PhaseStatus::Done]);
    assert_eq!(fake.starts.lock().unwrap().len(), 2);
    rig.cancel.cancel();
}

#[tokio::test]
async fn a_run_command_carries_its_scope() {
    let fake = Fake::new(false, "");
    let handle = systemprompt_plans_runner::PlansHandle::default();
    let executor: std::sync::Arc<dyn systemprompt_device_members::routines::RunExecutor> = fake;
    handle.attach_executor(executor);
    let state = tempfile::tempdir().unwrap();
    handle.attach_state(state.path().to_path_buf());
    let mut commands = handle.take_commands().unwrap();
    let project = tempfile::tempdir().unwrap();
    let dir = two_phases(project.path());
    handle.activate(&dir, "user").unwrap();
    handle
        .run_scoped(&dir, PlanRunMode::Local, PlanRunScope::NextPhase, None)
        .await
        .unwrap();
    let sent = commands.try_recv().unwrap();
    assert!(matches!(
        sent,
        systemprompt_plans_runner::PlansCommand::Run {
            scope: PlanRunScope::NextPhase,
            ..
        }
    ));
}
