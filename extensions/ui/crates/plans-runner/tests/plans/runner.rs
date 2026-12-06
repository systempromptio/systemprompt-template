use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use systemprompt_device_members::routines::plans::{Executor, PhaseStatus};
use systemprompt_device_members::routines::{
    ExecError, ExecRef, ExecStart, ExecUpdate, RunExecutor, RunPlace,
};
use systemprompt_harness::extension::BackgroundService;
use systemprompt_plans_runner::handle::{
    ChangeKind, PlanChange, PlanRunMode, PlansError, PlansHandle,
};
use systemprompt_plans_runner::reason::code;
use systemprompt_plans_runner::runner::{PlansRunner, load_runs};
use systemprompt_plans_runner::store::{PlanLocks, read_plan, write_phase};
use systemprompt_routines::model::{QuestionId, RoutineRunState, RunId};
use systemprompt_traits::CancellationToken;
use tokio::sync::broadcast;

use super::support::{PLANS, command, phase, plan};

pub(crate) struct Fake {
    refuse: bool,
    text: &'static str,
    updates: broadcast::Sender<ExecUpdate>,
    pub(crate) starts: Mutex<Vec<ExecStart>>,
}

impl Fake {
    pub(crate) fn new(refuse: bool, text: &'static str) -> Arc<Self> {
        Arc::new(Self {
            refuse,
            text,
            updates: broadcast::channel(16).0,
            starts: Mutex::new(Vec::new()),
        })
    }
}

#[async_trait]
impl RunExecutor for Fake {
    async fn available(&self, _place: RunPlace) -> Result<(), ExecError> {
        if self.refuse {
            Err(ExecError::Withheld)
        } else {
            Ok(())
        }
    }

    async fn start(&self, start: ExecStart) -> Result<ExecRef, ExecError> {
        let count = {
            let mut starts = self.starts.lock().unwrap();
            starts.push(start);
            starts.len()
        };
        let run = ExecRef::Farm(RunId::try_new(format!("run-{count}")).unwrap());
        let (sender, ended, text) = (self.updates.clone(), run.clone(), self.text.to_owned());
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let _sent = sender.send(ExecUpdate::Ended {
                run: ended,
                state: RoutineRunState::Ok,
                text: Some(text),
                failure: None,
            });
        });
        Ok(run)
    }

    fn updates(&self) -> broadcast::Receiver<ExecUpdate> {
        self.updates.subscribe()
    }

    async fn answer(
        &self,
        _run: &ExecRef,
        _question: &QuestionId,
        _text: &str,
    ) -> Result<(), ExecError> {
        Ok(())
    }

    async fn stop(&self, _run: &ExecRef) -> Result<(), ExecError> {
        Ok(())
    }
}

pub(crate) struct Rig {
    pub(crate) handle: PlansHandle,
    pub(crate) cancel: CancellationToken,
    pub(crate) state: tempfile::TempDir,
}

pub(crate) fn rig(fake: &Arc<Fake>) -> Rig {
    let handle = PlansHandle::default();
    let executor: Arc<dyn RunExecutor> = Arc::<Fake>::clone(fake);
    handle.attach_executor(executor);
    let state = tempfile::tempdir().unwrap();
    let runner = PlansRunner::new(handle.clone(), state.path().to_path_buf(), PLANS.into());
    let cancel = CancellationToken::new();
    let token = cancel.clone();
    tokio::spawn(async move { runner.run(token).await });
    handle.attach_state(state.path().to_path_buf());
    Rig {
        handle,
        cancel,
        state,
    }
}

pub(crate) async fn until(
    changes: &mut broadcast::Receiver<PlanChange>,
    wanted: impl Fn(&PlanChange) -> bool + Send + Sync,
) -> PlanChange {
    tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            if let Ok(change) = changes.recv().await
                && wanted(&change)
            {
                return change;
            }
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn a_run_drives_each_phase_to_done_through_the_executor() {
    let fake = Fake::new(false, "did it\nPHASE COMPLETE");
    let rig = rig(&fake);
    let project = tempfile::tempdir().unwrap();
    let dir = plan(project.path(), "Two steps");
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
    assert!(matches!(
        rig.handle.run(&dir, PlanRunMode::Local, None).await,
        Err(PlansError::NotActivated)
    ));
    rig.handle.activate(&dir, "user").unwrap();
    let mut changes = rig.handle.changes();
    rig.handle
        .run(&dir, PlanRunMode::Local, None)
        .await
        .unwrap();
    until(&mut changes, |change| change.kind == ChangeKind::Ended).await;
    let read = read_plan(&dir).unwrap();
    assert!(
        read.phases
            .iter()
            .all(|phase| phase.status() == PhaseStatus::Done)
    );
    let starts = fake.starts.lock().unwrap();
    assert_eq!(starts.len(), 2);
    assert_eq!(starts[0].place, RunPlace::Local);
    assert_eq!(starts[0].model.as_deref(), Some("sonnet"));
    assert_eq!(starts[1].model.as_deref(), Some("haiku"));
    assert_eq!(starts[0].directory, project.path());
    assert_eq!(load_runs(rig.state.path()).unwrap().plans.len(), 0);
    rig.cancel.cancel();
}

#[tokio::test]
async fn a_withheld_place_starts_nothing() {
    let fake = Fake::new(true, "");
    let rig = rig(&fake);
    let project = tempfile::tempdir().unwrap();
    let dir = plan(project.path(), "Withheld");
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Sonnet, None),
        "first",
    )
    .unwrap();
    rig.handle.activate(&dir, "user").unwrap();
    let refused = rig.handle.run(&dir, PlanRunMode::Farm, None).await;
    assert!(matches!(refused, Err(PlansError::Withheld)));
    assert_eq!(*fake.starts.lock().unwrap(), Vec::<ExecStart>::new());
    rig.cancel.cancel();
}

#[tokio::test]
async fn a_session_without_the_completion_line_is_interrupted() {
    let fake = Fake::new(false, "stopped early");
    let rig = rig(&fake);
    let project = tempfile::tempdir().unwrap();
    let dir = plan(project.path(), "Cut");
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Opus, Some(command("true", None))),
        "first",
    )
    .unwrap();
    rig.handle.activate(&dir, "user").unwrap();
    let mut changes = rig.handle.changes();
    rig.handle
        .run(&dir, PlanRunMode::Local, None)
        .await
        .unwrap();
    until(&mut changes, |change| {
        change.kind == ChangeKind::Phase(PhaseStatus::Interrupted)
    })
    .await;
    assert_eq!(
        read_plan(&dir).unwrap().phases[0].status(),
        PhaseStatus::Interrupted
    );
    rig.cancel.cancel();
}

#[tokio::test]
async fn a_here_phase_with_no_conversation_port_is_withheld_and_a_person_phase_waits() {
    let fake = Fake::new(false, "");
    let rig = rig(&fake);
    let project = tempfile::tempdir().unwrap();
    let dir = plan(project.path(), "Here");
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Here, None),
        "first",
    )
    .unwrap();
    rig.handle.activate(&dir, "user").unwrap();
    let mut changes = rig.handle.changes();
    rig.handle
        .run(&dir, PlanRunMode::Local, None)
        .await
        .unwrap();
    let refused = until(&mut changes, |change| {
        matches!(change.kind, ChangeKind::Phase(PhaseStatus::Blocked))
    })
    .await;
    assert_eq!(refused.phase.as_deref(), Some("01-a"));
    assert_eq!(*fake.starts.lock().unwrap(), Vec::<ExecStart>::new());
    let read = read_plan(&dir).unwrap();
    assert!(
        read.phases[0]
            .result
            .as_deref()
            .is_some_and(|text| text.contains(code::WITHHELD))
    );
    rig.cancel.cancel();
}

#[tokio::test]
async fn a_person_phase_is_closed_by_finish() {
    let fake = Fake::new(false, "");
    let rig = rig(&fake);
    let project = tempfile::tempdir().unwrap();
    let dir = plan(project.path(), "Person");
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-a",
        &phase(Executor::Person, None),
        "first",
    )
    .unwrap();
    rig.handle.activate(&dir, "user").unwrap();
    let mut changes = rig.handle.changes();
    rig.handle
        .run(&dir, PlanRunMode::Local, None)
        .await
        .unwrap();
    until(&mut changes, |change| {
        change.kind == ChangeKind::Phase(PhaseStatus::Person)
    })
    .await;
    rig.handle.finish(&dir, "01-a").unwrap();
    until(&mut changes, |change| change.kind == ChangeKind::Ended).await;
    assert_eq!(
        read_plan(&dir).unwrap().phases[0].status(),
        PhaseStatus::Done
    );
    rig.cancel.cancel();
}
