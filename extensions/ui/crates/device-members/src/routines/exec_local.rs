//! The local place: a run is an engine session, followed through its events.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;

use systemprompt_engine::run::{EngineEvent, ErrorKind, RunStatus};
use systemprompt_identifiers::engine::SessionId;
use systemprompt_models::session::run::QuestionAsk;
use systemprompt_routines::model::{
    QuestionId as RunQuestionId, RoutineFailure, RoutineFailureCode, RoutineQuestion,
    RoutineRunState,
};
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

use super::exec_error::ExecError;
use super::execution::{ExecRef, ExecStart, ExecUpdate, RunPlace};
use super::run_engine::{RunEngine, RunStart, RunStartError};
use crate::members::task_set::TaskSet;

pub(super) async fn start(
    engine: Arc<dyn RunEngine>,
    start: &ExecStart,
    updates: broadcast::Sender<ExecUpdate>,
    followers: &TaskSet,
) -> Result<ExecRef, ExecError> {
    if start.resume.is_some() {
        return Err(ExecError::NoResume {
            place: RunPlace::Local,
        });
    }
    let heard = engine.events();
    let opened = engine
        .begin(RunStart {
            directory: start.directory.clone(),
            text: start.text.clone(),
            agent: start.agent.clone(),
            model: start.model.clone(),
        })
        .await?;
    let session = SessionId::parse(&opened)
        .map_err(|_unparsable| RunStartError("the engine named no session".to_owned()))?;
    followers.spawn(
        "routines-local-follow",
        follow(engine, heard, session.clone(), updates),
    );
    Ok(ExecRef::Local(session))
}

async fn follow(
    engine: Arc<dyn RunEngine>,
    mut heard: broadcast::Receiver<EngineEvent>,
    session: SessionId,
    updates: broadcast::Sender<ExecUpdate>,
) {
    loop {
        let event = match heard.recv().await {
            Ok(event) => event,
            Err(RecvError::Lagged(_)) => continue,
            Err(RecvError::Closed) => return,
        };
        let Some(update) = update_of(engine.as_ref(), &session, &event).await else {
            continue;
        };
        let ended = matches!(update, ExecUpdate::Ended { .. });
        // Why: discard-ok: no listener means nobody follows the run; it goes on.
        let _sent = updates.send(update);
        if ended {
            return;
        }
    }
}

async fn update_of(
    engine: &dyn RunEngine,
    own: &SessionId,
    event: &EngineEvent,
) -> Option<ExecUpdate> {
    let run = ExecRef::Local(own.clone());
    match event {
        EngineEvent::Status {
            session,
            status: RunStatus::Idle,
        } if session == own => Some(ExecUpdate::Ended {
            run,
            state: RoutineRunState::Ok,
            text: engine.last_text(own.as_str()).await,
            failure: None,
        }),
        EngineEvent::SessionError { session, error } if session == own => {
            let (state, failure) = if error.kind == ErrorKind::Aborted {
                (RoutineRunState::Cancelled, None)
            } else {
                let failure = RoutineFailure {
                    code: RoutineFailureCode::Failed,
                    message: error.message.clone(),
                    retryable: true,
                    fields: None,
                };
                (RoutineRunState::Failed, Some(failure))
            };
            Some(ExecUpdate::Ended {
                run,
                state,
                text: None,
                failure,
            })
        },
        EngineEvent::QuestionAsked(ask) if &ask.session == own => {
            question_of(ask).map(|question| ExecUpdate::Asked { run, question })
        },
        _ => None,
    }
}

fn question_of(ask: &QuestionAsk) -> Option<RoutineQuestion> {
    let first = ask.questions.first()?;
    Some(RoutineQuestion {
        id: RunQuestionId::try_new(ask.id.as_str()).ok()?,
        text: first.question.clone(),
        choices: first
            .options
            .iter()
            .map(|option| option.label.clone())
            .collect(),
        expires: None,
    })
}
