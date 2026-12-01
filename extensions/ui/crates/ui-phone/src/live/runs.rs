//! Running the runs list's and the schedules' intents: the filter, a start,
//! and creating, pausing, resuming and firing a schedule now. A start whose
//! repository address carries a credential is refused here, before it is
//! sent, and said on the start form rather than as a notice.

use std::sync::Arc;

use systemprompt_identifiers::{AgentName, ScheduledJobId};
use systemprompt_mobile::{
    CreateScheduleRequest, MobileError, RepositoryCheckout, RunFilter, RunList, RunSchedules,
    ScheduleCadence, StartRemoteSessionRequest, WorkspaceSource,
};
use systemprompt_models::sessions::SessionState;

use super::{Inner, Update};
use crate::model::RunScope;
use crate::state::Intent;

fn list(inner: &Inner) -> Result<Arc<RunList>, MobileError> {
    inner
        .surfaces()
        .run_list
        .clone()
        .ok_or(MobileError::NotFound)
}

fn schedules(inner: &Inner) -> Result<Arc<RunSchedules>, MobileError> {
    inner
        .surfaces()
        .schedules
        .clone()
        .ok_or(MobileError::NotFound)
}

fn schedule(id: String) -> Result<ScheduledJobId, MobileError> {
    ScheduledJobId::try_new(id).map_err(|_unparsable| MobileError::NotFound)
}

fn agent(name: String) -> Result<AgentName, MobileError> {
    AgentName::try_new(name).map_err(|_unparsable| MobileError::NotFound)
}

fn filter(scope: RunScope) -> RunFilter {
    let states = match scope {
        RunScope::All => Vec::new(),
        RunScope::Active => vec![
            SessionState::Running,
            SessionState::AwaitingApproval,
            SessionState::Idle,
        ],
        RunScope::Finished => vec![
            SessionState::Completed,
            SessionState::Failed,
            SessionState::Cancelled,
        ],
    };
    RunFilter {
        states,
        modes: Vec::new(),
    }
}

async fn start(inner: &Arc<Inner>, request: StartRemoteSessionRequest) -> Result<(), MobileError> {
    match list(inner)?.start(request).await {
        Err(MobileError::InvalidAddress) => {
            inner.push(Update::StartAddressFault);
            Ok(())
        },
        other => other,
    }
}

pub(super) async fn act(inner: &Arc<Inner>, intent: Intent) -> Result<(), MobileError> {
    match intent {
        Intent::FilterRuns(scope) => list(inner)?.set_filter(filter(scope)).await,
        Intent::StartRun {
            agent: who,
            prompt,
            repository,
        } => {
            let workspace = repository.map_or(WorkspaceSource::None, |(repository, git_ref)| {
                WorkspaceSource::RepositoryCheckout(RepositoryCheckout {
                    repository,
                    git_ref,
                })
            });
            let request = StartRemoteSessionRequest {
                agent: agent(who)?,
                prompt,
                workspace,
            };
            start(inner, request).await
        },
        Intent::CreateSchedule {
            name,
            agent: who,
            prompt,
            cron,
        } => {
            let request = CreateScheduleRequest {
                name,
                agent: agent(who)?,
                prompt,
                workspace: WorkspaceSource::None,
                cadence: ScheduleCadence { cron },
            };
            schedules(inner)?.create(request).await
        },
        Intent::PauseSchedule(id) => schedules(inner)?.pause(schedule(id)?).await,
        Intent::ResumeSchedule(id) => schedules(inner)?.resume(schedule(id)?).await,
        Intent::RunScheduleNow(id) => schedules(inner)?.run_now(schedule(id)?).await,
        _ => Ok(()),
    }
}
