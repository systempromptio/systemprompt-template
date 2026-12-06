use std::path::{Path, PathBuf};

use systemprompt_device_members::routines::plans::{
    Executor, PhaseFront, PlanLevel, Verify, VerifyKind,
};
use systemprompt_plans_runner::store::{self, NewPlan};

pub(crate) const PLANS: &str = ".dynwork/plans";

pub(crate) fn phase(executor: Executor, verify: Option<Verify>) -> PhaseFront {
    PhaseFront {
        title: None,
        executor,
        agent: None,
        assignee: None,
        depends: Vec::new(),
        risk: Vec::new(),
        rounds: None,
        red_first: None,
        verify,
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

pub(crate) fn command(run: &str, timeout: Option<u64>) -> Verify {
    Verify {
        kind: VerifyKind::Command,
        run: Some(run.to_owned()),
        timeout,
        expect: None,
    }
}

pub(crate) fn plan(project: &Path, title: &str) -> PathBuf {
    store::create_plan(
        &project.join(PLANS),
        &NewPlan {
            title,
            level: PlanLevel::Simple,
            conversation: "ses_conversation",
            by: "agent",
            now: chrono::Utc::now(),
            goal: "the goal",
            body: "the plan",
        },
    )
    .unwrap()
}
