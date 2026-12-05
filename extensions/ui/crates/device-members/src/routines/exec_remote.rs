//! The remote place: a run is a remote session on the instance, followed by
//! polling its state.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use systemprompt_identifiers::{AgentName, ContextId, MessageId};
use systemprompt_models::sessions::{
    ClientControl, ExecutionMode, ModeAvailability, ModeAvailabilityReport, ModeUnavailable,
    SessionState, StartRemoteSessionRequest, StartRemoteSessionResponse, WorkspaceSource,
};
use systemprompt_routines::model::{RoutineFailure, RoutineFailureCode, RoutineRunState};
use tokio::sync::broadcast;

use super::exec_error::ExecError;
use super::execution::{ExecRef, ExecStart, ExecUpdate};
use crate::members::task_set::TaskSet;

/// Why a remote sessions call did not go through; the client's failure is its
/// source.
#[derive(Debug, thiserror::Error)]
#[error("the remote sessions call failed")]
pub struct RemoteCallError(#[source] Box<dyn std::error::Error + Send + Sync>);

impl RemoteCallError {
    pub fn new<E>(source: E) -> Self
    where
        E: std::error::Error + Send + Sync + 'static,
    {
        Self(Box::new(source))
    }
}

/// The instance's remote sessions as the executor reaches them.
///
/// Held as `Arc<dyn RemoteSessions>`, so it uses `#[async_trait]`.
#[async_trait]
pub trait RemoteSessions: Send + Sync {
    async fn modes(&self) -> Result<ModeAvailabilityReport, RemoteCallError>;
    async fn start(
        &self,
        request: &StartRemoteSessionRequest,
    ) -> Result<StartRemoteSessionResponse, RemoteCallError>;
    async fn state(&self, context: &ContextId) -> Result<SessionState, RemoteCallError>;
    async fn control(
        &self,
        context: &ContextId,
        command: ClientControl,
    ) -> Result<(), RemoteCallError>;
}

pub(super) async fn available(remote: &dyn RemoteSessions) -> Result<(), ExecError> {
    let report = remote.modes().await?;
    let availability = report
        .modes
        .iter()
        .find(|offer| offer.mode == ExecutionMode::Remote)
        .map_or(
            ModeAvailability::Unavailable {
                reason: ModeUnavailable::NotEnabledOnThisInstance,
            },
            |offer| offer.availability,
        );
    match availability {
        ModeAvailability::Available => Ok(()),
        ModeAvailability::Unavailable { reason } => Err(ExecError::ModeUnavailable { reason }),
    }
}

pub(super) async fn start(
    remote: Arc<dyn RemoteSessions>,
    start: &ExecStart,
    updates: broadcast::Sender<ExecUpdate>,
    followers: &TaskSet,
    poll: Duration,
) -> Result<ExecRef, ExecError> {
    available(remote.as_ref()).await?;
    let context = match &start.resume {
        Some(ExecRef::Remote(context)) => {
            steer(remote.as_ref(), context, &start.text).await?;
            context.clone()
        },
        Some(_) => return Err(ExecError::WrongPlace),
        None => {
            let agent = start
                .agent
                .as_deref()
                .and_then(|agent| AgentName::try_new(agent).ok())
                .ok_or(ExecError::NoAgent)?;
            let request = StartRemoteSessionRequest {
                message_id: MessageId::generate(),
                agent,
                prompt: start.text.clone(),
                workspace: WorkspaceSource::None,
                context: Vec::new(),
            };
            remote.start(&request).await?.context_id
        },
    };
    followers.spawn(
        "routines-remote-follow",
        follow(remote, context.clone(), updates, poll),
    );
    Ok(ExecRef::Remote(context))
}

async fn follow(
    remote: Arc<dyn RemoteSessions>,
    context: ContextId,
    updates: broadcast::Sender<ExecUpdate>,
    poll: Duration,
) {
    loop {
        tokio::time::sleep(poll).await;
        let Ok(state) = remote.state(&context).await else {
            continue;
        };
        let (state, failure) = match state {
            SessionState::Completed | SessionState::Released => (RoutineRunState::Ok, None),
            SessionState::Cancelled => (RoutineRunState::Cancelled, None),
            SessionState::Failed => {
                let failure = RoutineFailure {
                    code: RoutineFailureCode::Failed,
                    message: String::new(),
                    retryable: true,
                    fields: None,
                };
                (RoutineRunState::Failed, Some(failure))
            },
            SessionState::Running
            | SessionState::AwaitingApproval
            | SessionState::Idle
            | SessionState::Offline => continue,
        };
        // Why: discard-ok: no listener means nobody follows the run.
        let _sent = updates.send(ExecUpdate::Ended {
            run: ExecRef::Remote(context),
            state,
            text: None,
            failure,
        });
        return;
    }
}

pub(super) async fn steer(
    remote: &dyn RemoteSessions,
    context: &ContextId,
    text: &str,
) -> Result<(), ExecError> {
    let command = ClientControl::Steer {
        message_id: MessageId::generate(),
        text: text.to_owned(),
        context: Vec::new(),
    };
    Ok(remote.control(context, command).await?)
}

pub(super) async fn cancel(
    remote: &dyn RemoteSessions,
    context: &ContextId,
) -> Result<(), ExecError> {
    Ok(remote.control(context, ClientControl::Cancel).await?)
}

#[cfg(feature = "client")]
#[async_trait]
impl RemoteSessions for systemprompt_client::PhoneClient {
    async fn modes(&self) -> Result<ModeAvailabilityReport, RemoteCallError> {
        self.session_modes(systemprompt_models::sessions::ClientSurface::Desktop)
            .await
            .map_err(RemoteCallError::new)
    }

    async fn start(
        &self,
        request: &StartRemoteSessionRequest,
    ) -> Result<StartRemoteSessionResponse, RemoteCallError> {
        self.start_remote_session(request)
            .await
            .map_err(RemoteCallError::new)
    }

    async fn state(&self, context: &ContextId) -> Result<SessionState, RemoteCallError> {
        self.read_session(context)
            .await
            .map(|detail| detail.summary.state)
            .map_err(RemoteCallError::new)
    }

    async fn control(
        &self,
        context: &ContextId,
        command: ClientControl,
    ) -> Result<(), RemoteCallError> {
        self.control_session(context, command)
            .await
            .map_err(RemoteCallError::new)
    }
}
