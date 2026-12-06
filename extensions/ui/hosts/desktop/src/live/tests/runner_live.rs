//! The plans runner over a real engine: the live services started over a
//! data root signed in to an isolated instance (the quad rig on its own
//! port), a one-phase plan run locally through the routines member's
//! executor, and the phase settled with its session recorded in the plan
//! file. Skipped with a message when no instance is configured
//! (`PLANS_LIVE_ROOT` names the signed-in data root).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use systemprompt_device_members::routines::RunExecutor;
use systemprompt_device_members::routines::plans::{
    Executor, PhaseFront, PhaseStatus, PlanLevel, Verify, VerifyKind,
};
use systemprompt_harness::extension::BackgroundService;
use systemprompt_plans_runner::handle::{ChangeKind, PlanRunMode, PlansHandle};
use systemprompt_plans_runner::runner::PlansRunner;
use systemprompt_plans_runner::store::{self, NewPlan, PlanLocks, read_plan, write_phase};
use systemprompt_traits::CancellationToken;
use tokio::runtime::Builder;

use super::super::paths::LivePaths;
use super::super::services::Services;

const ROOT: &str = "PLANS_LIVE_ROOT";
const PLANS: &str = ".dynwork/plans";
const SETTLE: Duration = Duration::from_secs(180);

fn phase() -> PhaseFront {
    PhaseFront {
        title: None,
        executor: Executor::Sonnet,
        agent: None,
        assignee: None,
        depends: Vec::new(),
        risk: Vec::new(),
        rounds: None,
        red_first: None,
        verify: Some(Verify {
            kind: VerifyKind::Command,
            run: Some("true".to_owned()),
            timeout: None,
            expect: None,
        }),
        status: None,
        session: None,
        started: None,
        ended: None,
        round: None,
        exit: None,
        files: Vec::new(),
        files_before: Vec::new(),
        files_session: None,
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("runner-live-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

fn plan(project: &Path) -> PathBuf {
    let dir = store::create_plan(
        &project.join(PLANS),
        &NewPlan {
            title: "Live step",
            level: PlanLevel::Simple,
            conversation: "ses_live",
            by: "agent",
            now: chrono::Utc::now(),
            goal: "one step through a real engine",
            body: "Reply with the line PHASE COMPLETE and nothing else.",
        },
    )
    .unwrap_or_else(|e| panic!("{e}"));
    write_phase(
        &PlanLocks::default(),
        &dir,
        "01-say",
        &phase(),
        "Reply with the line PHASE COMPLETE and nothing else.",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    dir
}

async fn live_step(root: PathBuf) {
    let paths = LivePaths::under(root.clone(), root.join("home"));
    let services = Services::start(systemprompt_harness_brand::identity(), paths)
        .unwrap_or_else(|e| panic!("the live services did not start: {e}"));
    let executor: Arc<dyn RunExecutor> = services.routines.executor();
    let handle = PlansHandle::default();
    handle.attach_executor(executor);
    let state = scratch("state");
    handle.attach_state(state.clone());
    let runner = PlansRunner::new(handle.clone(), state, PLANS.into());
    let cancel = CancellationToken::new();
    let token = cancel.clone();
    tokio::spawn(async move { runner.run(token).await });
    let project = scratch("project");
    let dir = plan(&project);
    handle
        .activate(&dir, "user")
        .unwrap_or_else(|e| panic!("{e:?}"));
    let mut changes = handle.changes();
    handle
        .run(&dir, PlanRunMode::Local, None)
        .await
        .unwrap_or_else(|e| panic!("the engine refused the run: {e:?}"));
    tokio::time::timeout(SETTLE, async {
        loop {
            if let Ok(change) = changes.recv().await
                && change.kind == ChangeKind::Ended
            {
                return;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the plan did not settle within {SETTLE:?}"));
    let read = read_plan(&dir).unwrap_or_else(|e| panic!("{e}"));
    let step = read
        .phases
        .first()
        .unwrap_or_else(|| panic!("the phase is there"));
    assert!(
        step.front.session.is_some(),
        "the engine's session is recorded"
    );
    assert_eq!(step.status(), PhaseStatus::Done, "{:?}", step.front);
    cancel.cancel();
    services.shutdown().await;
}

#[test]
fn a_plan_step_runs_on_a_real_engine_and_its_result_lands() {
    let Some(root) = std::env::var_os(ROOT).map(PathBuf::from) else {
        // Why: discard-ok: the skip line is for the person reading the run.
        let _said = writeln!(
            std::io::stderr(),
            "skipped: {ROOT} names no data root signed in to an isolated instance"
        );
        return;
    };
    Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"))
        .block_on(live_step(root));
}
