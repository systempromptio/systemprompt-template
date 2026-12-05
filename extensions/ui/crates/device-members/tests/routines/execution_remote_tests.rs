//! The remote place over a scripted sessions client: availability follows
//! the instance's report, a start opens a session with its agent and ends
//! when the session completes, and answers and stops steer and cancel it.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use systemprompt::identifiers::ContextId;
use systemprompt::models::sessions::{
    ClientControl, ClientSurface, ExecutionMode, ModeAvailability, ModeAvailabilityReport,
    ModeOffer, ModeUnavailable, RemoteIsolation, SessionState, StartRemoteSessionRequest,
    StartRemoteSessionResponse,
};
use systemprompt::routines::model::{QuestionId, RoutineRunState};
use systemprompt_device_members::routines::{
    ExecError, ExecRef, ExecUpdate, RemoteCallError, RemoteSessions, RoutinesExecutor, RunExecutor,
    RunPlace,
};

use super::execution_tests::{next, start_at};
use super::support::Rig;

/// A sessions client whose modes, states and controls a test scripts.
struct ScriptedRemote {
    availability: ModeAvailability,
    state: Mutex<SessionState>,
    started: Mutex<Vec<StartRemoteSessionRequest>>,
    controls: Mutex<Vec<ClientControl>>,
}

impl ScriptedRemote {
    fn new(availability: ModeAvailability) -> Arc<Self> {
        Arc::new(Self {
            availability,
            state: Mutex::new(SessionState::Running),
            started: Mutex::new(Vec::new()),
            controls: Mutex::new(Vec::new()),
        })
    }
}

#[async_trait]
impl RemoteSessions for ScriptedRemote {
    async fn modes(&self) -> Result<ModeAvailabilityReport, RemoteCallError> {
        Ok(ModeAvailabilityReport {
            surface: ClientSurface::Desktop,
            modes: vec![ModeOffer {
                mode: ExecutionMode::Remote,
                availability: self.availability,
            }],
        })
    }

    async fn start(
        &self,
        request: &StartRemoteSessionRequest,
    ) -> Result<StartRemoteSessionResponse, RemoteCallError> {
        self.started.lock().unwrap().push(request.clone());
        Ok(StartRemoteSessionResponse {
            context_id: ContextId::generate(),
            mode: ExecutionMode::Remote,
            isolation: RemoteIsolation::Sandbox,
        })
    }

    async fn state(&self, _context: &ContextId) -> Result<SessionState, RemoteCallError> {
        Ok(*self.state.lock().unwrap())
    }

    async fn control(
        &self,
        _context: &ContextId,
        command: ClientControl,
    ) -> Result<(), RemoteCallError> {
        self.controls.lock().unwrap().push(command);
        Ok(())
    }
}

fn rig(remote: &Arc<ScriptedRemote>) -> (Rig, RoutinesExecutor) {
    let rig = Rig::new();
    let attached: Arc<dyn RemoteSessions> = Arc::<ScriptedRemote>::clone(remote);
    let executor = RoutinesExecutor::new(
        rig.handle.clone(),
        None,
        Some(attached),
        Duration::from_millis(10),
    );
    (rig, executor)
}

#[tokio::test]
async fn a_remote_start_follows_its_session_to_its_end() {
    let remote = ScriptedRemote::new(ModeAvailability::Available);
    let (_rig, executor) = rig(&remote);
    let mut updates = executor.updates();
    executor.available(RunPlace::Remote).await.unwrap();
    let mut start = start_at(RunPlace::Remote);
    start.agent = Some("developer_agent".to_owned());
    let run = executor.start(start).await.unwrap();
    assert_eq!(remote.started.lock().unwrap()[0].prompt, "Do the phase.");
    let ExecRef::Remote(_) = &run else {
        panic!("a remote session");
    };
    let question = QuestionId::try_new("q-1").unwrap();
    executor.answer(&run, &question, "go on").await.unwrap();
    executor.stop(&run).await.unwrap();
    let controls = remote.controls.lock().unwrap().clone();
    assert_eq!(controls.len(), 2);
    assert!(
        matches!(&controls[0], ClientControl::Steer { text, context, .. } if text == "go on" && context.is_empty()),
        "{controls:?}"
    );
    assert_eq!(controls[1], ClientControl::Cancel);
    *remote.state.lock().unwrap() = SessionState::Completed;
    assert_eq!(
        next(&mut updates).await,
        ExecUpdate::Ended {
            run,
            state: RoutineRunState::Ok,
            text: None,
            failure: None,
        }
    );
}

#[tokio::test]
async fn a_remote_start_needs_its_agent_and_the_offered_mode() {
    let remote = ScriptedRemote::new(ModeAvailability::Available);
    let (_rig, executor) = rig(&remote);
    assert!(matches!(
        executor.start(start_at(RunPlace::Remote)).await,
        Err(ExecError::NoAgent)
    ));
    let refused = ScriptedRemote::new(ModeAvailability::Unavailable {
        reason: ModeUnavailable::NoSandboxBackend,
    });
    let (_rig, executor) = rig(&refused);
    assert!(matches!(
        executor.available(RunPlace::Remote).await,
        Err(ExecError::ModeUnavailable {
            reason: ModeUnavailable::NoSandboxBackend
        })
    ));
    assert_eq!(refused.started.lock().unwrap().len(), 0);
}
