//! Running the runs list's intents: the filter and a start. A start whose
//! repository address carries a credential is refused here, before it is
//! sent, and said on the start form rather than as a notice.

use std::sync::Arc;

use systemprompt_identifiers::AgentName;
use systemprompt_mobile::{
    MobileError, RepositoryCheckout, RunFilter, RunList, StartRemoteSessionRequest, WorkspaceSource,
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
                context: Vec::new(),
            };
            start(inner, request).await
        },
        _ => Ok(()),
    }
}
