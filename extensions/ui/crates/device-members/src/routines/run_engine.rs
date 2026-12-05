//! [`RunEngine`]: the engine as a local routine's run reaches it, and its
//! implementation over the harness's [`Engine`].
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::path::PathBuf;

use async_trait::async_trait;
use systemprompt::engine::run::{Engine, EngineEvent, PromptInput, RunStatus};
use systemprompt::identifiers::engine::{QuestionId, SessionId};
use systemprompt::models::session::run::Delivery;
use systemprompt::models::session::{PartBody, Role};
use tokio::sync::broadcast;

/// What a run's session is opened with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunStart {
    pub directory: PathBuf,
    pub text: String,
    pub agent: Option<String>,
    pub model: Option<String>,
}

/// Why a run's session did not open.
#[derive(Debug, Clone, thiserror::Error)]
#[error("the run's session did not start: {0}")]
pub struct RunStartError(pub String);

/// The engine as the runner reaches it: open a prompted session, answer its
/// question, stop it, and tell whether it is still going.
///
/// The runner holds it as `Arc<dyn RunEngine>`, so it uses `#[async_trait]`.
#[async_trait]
pub trait RunEngine: Send + Sync {
    fn events(&self) -> broadcast::Receiver<EngineEvent>;
    async fn begin(&self, start: RunStart) -> Result<String, RunStartError>;
    fn answer(&self, question: &str, text: &str) -> bool;
    fn stop(&self, session: &str) -> bool;
    fn going(&self, session: &str) -> bool;

    async fn last_text(&self, _session: &str) -> Option<String> {
        None
    }
}

#[async_trait]
impl RunEngine for Engine {
    fn events(&self) -> broadcast::Receiver<EngineEvent> {
        self.subscribe()
    }

    async fn begin(&self, start: RunStart) -> Result<String, RunStartError> {
        let failed =
            |error: systemprompt::engine::run::EngineError| RunStartError(error.describe());
        let session = self.create(&start.directory).await.map_err(failed)?;
        let input = PromptInput {
            session_id: session.id.clone(),
            directory: start.directory,
            text: start.text,
            attachments: Vec::new(),
            agent: start.agent,
            model: start.model,
            delivery: Delivery::Queue,
            form: None,
            effort: None,
        };
        self.prompt(input).await.map_err(failed)?;
        Ok(session.id.to_string())
    }

    fn answer(&self, question: &str, text: &str) -> bool {
        QuestionId::parse(question)
            .is_ok_and(|id| self.answer_question(&id, Some(vec![vec![text.to_owned()]])))
    }

    fn stop(&self, session: &str) -> bool {
        SessionId::parse(session).is_ok_and(|id| self.abort(&id))
    }

    fn going(&self, session: &str) -> bool {
        SessionId::parse(session).is_ok_and(|id| self.status(&id) != RunStatus::Idle)
    }

    async fn last_text(&self, session: &str) -> Option<String> {
        let id = SessionId::parse(session).ok()?;
        let messages = self.messages(&id).await.ok()?;
        let last = messages
            .iter()
            .rev()
            .find(|message| message.message.role() == Role::Assistant)?;
        let text: Vec<&str> = last
            .parts
            .iter()
            .filter_map(|part| match &part.body {
                PartBody::Text {
                    text,
                    synthetic: false,
                } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        (!text.is_empty()).then(|| text.join("\n"))
    }
}
