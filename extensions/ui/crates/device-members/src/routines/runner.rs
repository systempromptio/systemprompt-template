//! [`RoutinesRunner`]: the local runs the clock starts, carried through the
//! engine from their first prompt to their end.
//!
//! A due run opens a session in its routine's folder, prompted with the
//! routine's instructions as the person's own prompt would be, with its agent
//! and model; the session is recorded on the run. The engine's events end the
//! run (finished, failed with its failure, or cancelled) and put a question
//! the session asks on the run until it is answered. Runs a closed app left
//! going are recorded failed (`restart`) once the engine is attached, and a
//! failed run plans its retry as its routine says.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use systemprompt::engine::run::{EngineEvent, ErrorKind, RunStatus};
use systemprompt::harness::extension::{BackgroundService, CancellationToken};
use systemprompt::identifiers::engine::SessionId;
use systemprompt::models::session::run::QuestionAsk;
use systemprompt::routines::clock::DueRun;
use systemprompt::routines::model::{
    QuestionId as RunQuestionId, RoutineConversation, RoutineFailure, RoutineFailureCode,
    RoutineQuestion, RunId,
};
use systemprompt::routines::store::{
    FOLDER, RunEnd, ask_run, begin_run, end_run, run_agent, run_of_session, run_prompt, settle_runs,
};
use tokio::sync::broadcast::error::RecvError;

use super::handle::RoutinesHandle;
use super::run_engine::{RunEngine, RunStart};

pub const LOCAL_SERVER: &str = "local";
const FOLDER_OPTION: &str = "folder";

/// Starts each due local run's session and follows it to its end.
#[derive(Debug, Clone)]
pub struct RoutinesRunner {
    handle: RoutinesHandle,
    home: PathBuf,
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

const fn failure(code: RoutineFailureCode, message: String) -> RoutineFailure {
    RoutineFailure {
        code,
        message,
        retryable: true,
        fields: None,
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

impl RoutinesRunner {
    pub const fn new(handle: RoutinesHandle, home: PathBuf) -> Self {
        Self { handle, home }
    }

    async fn end(&self, run: &RunId, end: RunEnd) {
        if let Err(error) = self
            .handle
            .update(|store| end_run(store, run, end, now_ms()))
            .await
        {
            tracing::warn!(error = %error, "a routine run's end could not be written");
        }
    }

    fn folder(&self, directory: Option<&str>) -> Result<PathBuf, RunEnd> {
        let Some(directory) = directory else {
            // Why: discard-ok: a home that cannot be made fails the session's own start,
            // which is recorded.
            let _made = std::fs::create_dir_all(&self.home);
            return Ok(self.home.clone());
        };
        let folder = Path::new(directory);
        if folder.is_dir() {
            return Ok(folder.to_path_buf());
        }
        Err(RunEnd::Failed(failure(
            RoutineFailureCode::NotFound,
            FOLDER.to_owned(),
        )))
    }

    pub async fn begin(&self, engine: &dyn RunEngine, due: &DueRun) {
        let store = self.handle.routines().await;
        let Some(stored) = store.routine(&due.routine) else {
            return;
        };
        let Some(prompt) = run_prompt(stored, due.planned.since) else {
            let unsupported = failure(RoutineFailureCode::Unsupported, "command".to_owned());
            return self.end(&due.run, RunEnd::Failed(unsupported)).await;
        };
        let named = stored
            .directory
            .as_deref()
            .or_else(|| stored.definition.option_str(FOLDER_OPTION));
        let directory = match self.folder(named) {
            Ok(directory) => directory,
            Err(end) => return self.end(&due.run, end).await,
        };
        let start = RunStart {
            directory,
            text: prompt.text.clone(),
            agent: run_agent(stored),
            model: stored.definition.model.clone(),
        };
        match engine.begin(start).await {
            Ok(session) => {
                let conversation = RoutineConversation::Session {
                    server: LOCAL_SERVER.to_owned(),
                    anchor: session.clone(),
                    session,
                };
                let begun = self
                    .handle
                    .update(|store| begin_run(store, &due.run, conversation, Some(prompt)))
                    .await;
                if let Err(error) = begun {
                    tracing::warn!(error = %error, "a routine run's session could not be recorded");
                }
            },
            Err(error) => {
                let failed = failure(RoutineFailureCode::Failed, error.to_string());
                self.end(&due.run, RunEnd::Failed(failed)).await;
            },
        }
    }

    async fn run_of(&self, session: &SessionId) -> Option<RunId> {
        let store = self.handle.routines().await;
        run_of_session(&store, session.as_str())
            .filter(|run| !run.state.finished())
            .map(|run| run.id.clone())
    }

    pub async fn hear(&self, event: &EngineEvent) {
        match event {
            EngineEvent::Status {
                session,
                status: RunStatus::Idle,
            } => {
                if let Some(run) = self.run_of(session).await {
                    self.end(&run, RunEnd::Finished).await;
                }
            },
            EngineEvent::SessionError { session, error } => {
                let Some(run) = self.run_of(session).await else {
                    return;
                };
                let end = if error.kind == ErrorKind::Aborted {
                    RunEnd::Cancelled
                } else {
                    RunEnd::Failed(failure(RoutineFailureCode::Failed, error.message.clone()))
                };
                self.end(&run, end).await;
            },
            EngineEvent::QuestionAsked(ask) => self.ask(&ask.session, question_of(ask)).await,
            EngineEvent::QuestionResolved { session, .. } => self.ask(session, None).await,
            _ => {},
        }
    }

    async fn ask(&self, session: &SessionId, question: Option<RoutineQuestion>) {
        let Some(run) = self.run_of(session).await else {
            return;
        };
        if let Err(error) = self
            .handle
            .update(|store| ask_run(store, &run, question))
            .await
        {
            tracing::warn!(error = %error, "a routine run's question could not be written");
        }
    }

    pub async fn settle(&self, engine: &dyn RunEngine, started: i64) {
        let live = |run: &systemprompt::routines::store::StoredRun| matches!(&run.conversation, Some(RoutineConversation::Session { session, .. }) if engine.going(session));
        let settled = self
            .handle
            .update(|store| settle_runs(store, started, now_ms(), live))
            .await;
        if let Err(error) = settled {
            tracing::warn!(error = %error, "the runs a closed app left going could not be settled");
        }
    }

    async fn engine(&self, cancel: &CancellationToken) -> Option<std::sync::Arc<dyn RunEngine>> {
        let mut engines = self.handle.engines();
        loop {
            let current = engines.borrow_and_update().clone();
            if let Some(engine) = current {
                return Some(engine);
            }
            tokio::select! {
                () = cancel.cancelled() => return None,
                changed = engines.changed() => changed.ok()?,
            }
        }
    }
}

#[async_trait]
impl BackgroundService for RoutinesRunner {
    fn name(&self) -> &'static str {
        "routines-runner"
    }

    async fn run(&self, cancel: CancellationToken) {
        let Some(engine) = self.engine(&cancel).await else {
            return;
        };
        let mut due = self.handle.due_runs();
        let mut heard = engine.events();
        self.settle(engine.as_ref(), now_ms()).await;
        loop {
            tokio::select! {
                () = cancel.cancelled() => return,
                run = due.recv() => match run {
                    Ok(run) => self.begin(engine.as_ref(), &run).await,
                    Err(RecvError::Lagged(_)) => {},
                    Err(RecvError::Closed) => return,
                },
                event = heard.recv() => match event {
                    Ok(event) => self.hear(&event).await,
                    Err(RecvError::Lagged(_)) => {},
                    Err(RecvError::Closed) => return,
                },
            }
        }
    }
}
