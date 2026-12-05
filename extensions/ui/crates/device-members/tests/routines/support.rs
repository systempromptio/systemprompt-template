use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use systemprompt_engine::run::{EngineEvent, ErrorKind, RunStatus, SessionFailure};
use systemprompt_harness::members::routines::contract::model::{
    DeviceId, RoutineDefinition, RoutineId, RunId,
};
use systemprompt_harness::members::routines::contract::store::{LocalEdit, StoredRun};
use systemprompt_harness::members::routines::{
    RoutinesExtension, RoutinesHandle, RoutinesRunner, RunEngine, RunStart, RunStartError,
};
use systemprompt_identifiers::engine::{CallId, IdClock, QuestionId, SessionId};
use systemprompt_models::session::run::{Question, QuestionAsk, QuestionOption};
use tokio::sync::broadcast;

use super::context::{context, provide};

/// An engine that opens sessions without a model and hears what it is told.
pub(crate) struct ScriptedEngine {
    clock: IdClock,
    events: broadcast::Sender<EngineEvent>,
    pub(crate) begun: Mutex<Vec<(String, RunStart)>>,
    pub(crate) answered: Mutex<Vec<(String, String)>>,
    pub(crate) live: Mutex<Vec<String>>,
    pub(crate) last: Mutex<Option<String>>,
}

impl ScriptedEngine {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            clock: IdClock::new(),
            events: broadcast::channel(8).0,
            begun: Mutex::new(Vec::new()),
            answered: Mutex::new(Vec::new()),
            live: Mutex::new(Vec::new()),
            last: Mutex::new(None),
        })
    }

    pub(crate) fn emit(&self, event: EngineEvent) {
        self.events.send(event).unwrap();
    }

    pub(crate) fn session(&self) -> SessionId {
        SessionId::parse(&self.begun.lock().unwrap().last().unwrap().0).unwrap()
    }

    pub(crate) fn idle(&self) -> EngineEvent {
        EngineEvent::Status {
            session: self.session(),
            status: RunStatus::Idle,
        }
    }

    pub(crate) fn failed(&self, message: &str) -> EngineEvent {
        EngineEvent::SessionError {
            session: self.session(),
            error: SessionFailure {
                kind: ErrorKind::Model,
                message: message.to_owned(),
            },
        }
    }

    pub(crate) fn asked(&self, text: &str, choices: &[&str]) -> EngineEvent {
        EngineEvent::QuestionAsked(QuestionAsk {
            id: QuestionId::mint(&self.clock),
            session: self.session(),
            call_id: CallId::try_new("call_1").unwrap(),
            questions: vec![Question {
                question: text.to_owned(),
                header: String::new(),
                options: choices
                    .iter()
                    .map(|label| QuestionOption {
                        label: (*label).to_owned(),
                        description: String::new(),
                    })
                    .collect(),
                multiple: false,
                free_text: false,
            }],
        })
    }
}

#[async_trait]
impl RunEngine for ScriptedEngine {
    fn events(&self) -> broadcast::Receiver<EngineEvent> {
        self.events.subscribe()
    }

    async fn begin(&self, start: RunStart) -> Result<String, RunStartError> {
        let session = SessionId::mint(&self.clock).to_string();
        self.live.lock().unwrap().push(session.clone());
        self.begun.lock().unwrap().push((session.clone(), start));
        Ok(session)
    }

    fn answer(&self, question: &str, text: &str) -> bool {
        self.answered
            .lock()
            .unwrap()
            .push((question.to_owned(), text.to_owned()));
        true
    }

    fn stop(&self, session: &str) -> bool {
        self.live.lock().unwrap().retain(|own| own != session);
        true
    }

    fn going(&self, session: &str) -> bool {
        self.live.lock().unwrap().iter().any(|own| own == session)
    }

    async fn last_text(&self, _session: &str) -> Option<String> {
        self.last.lock().unwrap().clone()
    }
}

/// A routines extension provided into a temporary root, its runner and a
/// scripted engine attached to it.
pub(crate) struct Rig {
    _root: tempfile::TempDir,
    pub(crate) handle: RoutinesHandle,
    pub(crate) runner: RoutinesRunner,
    pub(crate) engine: Arc<ScriptedEngine>,
}

impl Rig {
    pub(crate) fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let ctx = context(root.path());
        let extension = Arc::new(RoutinesExtension::default());
        provide(&extension, &ctx);
        let handle = extension.handle().clone();
        let engine = ScriptedEngine::new();
        let attached: Arc<dyn RunEngine> = engine.clone();
        handle.attach_engine(attached);
        let runner = RoutinesRunner::new(handle.clone(), root.path().join("home"));
        Self {
            _root: root,
            handle,
            runner,
            engine,
        }
    }

    pub(crate) async fn create(&self, definition: serde_json::Value, now: i64) -> RoutineId {
        let id = RoutineId::try_new("rtn_1").unwrap();
        let definition: RoutineDefinition = serde_json::from_value(definition).unwrap();
        self.handle
            .edit(
                LocalEdit::Create {
                    id: id.clone(),
                    definition,
                },
                now,
            )
            .await
            .unwrap();
        id
    }

    pub(crate) async fn run(&self, id: &RunId) -> StoredRun {
        self.handle
            .routines()
            .await
            .runs
            .into_iter()
            .find(|run| &run.id == id)
            .unwrap()
    }
}

pub(crate) fn device() -> DeviceId {
    DeviceId::try_new("a".repeat(32)).unwrap()
}

pub(crate) fn daily(retry: Option<serde_json::Value>) -> serde_json::Value {
    let mut definition = serde_json::json!({
        "name": "Digest",
        "instructions": { "kind": "prompt", "text": "Summarise." },
        "agent": "ops",
        "model": "claude-opus",
        "schedule": { "cron": "0 8 * * *", "timezone": "UTC" },
        "enabled": true,
        "options": { "permissions": "ask" }
    });
    if let Some(retry) = retry {
        definition["retry"] = retry;
    }
    definition
}
