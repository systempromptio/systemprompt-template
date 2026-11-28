//! Sessions, messages, parts and tool states the transcript tests are built
//! from.

use std::path::PathBuf;

use serde_json::Value;
use systemprompt_engine::run::{CallId, RunStatus};
use systemprompt_engine::store::{
    AssistantMessage, DiffSummary, JsonMap, Message, MessageId, MessageWithParts, Part, PartBody,
    ProjectId, Session, SessionId, ToolState, UserMessage,
};
use systemprompt_harness_views::state::session_model::{SessionModel, Snapshot};

use crate::TestResult;

pub(crate) fn loaded(id: &SessionId) -> SessionModel {
    let mut model = SessionModel::new(id.clone());
    model.load(Snapshot {
        session: Some(Session {
            id: id.clone(),
            project_id: ProjectId::mint(&crate::IDS),
            parent_id: None,
            directory: PathBuf::from("/work"),
            title: "Trace the parser".to_owned(),
            agent: None,
            model: None,
            permission: None,
            revert: None,
            summary: DiffSummary::default(),
            metadata: JsonMap::new(),
            created_at: 1,
            updated_at: 1,
            archived_at: None,
        }),
        messages: Vec::new(),
        todos: Vec::new(),
        permissions: Vec::new(),
        questions: Vec::new(),
        status: RunStatus::Idle,
    });
    model
}

pub(crate) fn user(session: &SessionId) -> UserMessage {
    UserMessage::new(&crate::IDS, session.clone(), "build", "model")
}

pub(crate) fn assistant(session: &SessionId, parent: &MessageId) -> AssistantMessage {
    AssistantMessage::new(
        &crate::IDS,
        session.clone(),
        parent.clone(),
        "build",
        "model",
    )
}

pub(crate) fn part(session: &SessionId, message: &MessageId, body: PartBody) -> Part {
    Part::new(&crate::IDS, session.clone(), message.clone(), body)
}

pub(crate) fn text(session: &SessionId, message: &MessageId, text: &str) -> Part {
    part(
        session,
        message,
        PartBody::Text {
            text: text.to_owned(),
            synthetic: false,
        },
    )
}

pub(crate) fn reasoning(session: &SessionId, message: &MessageId, text: &str) -> Part {
    part(
        session,
        message,
        PartBody::Reasoning {
            text: text.to_owned(),
            provider_data: None,
        },
    )
}

pub(crate) fn call(name: &str, state: ToolState) -> TestResult<PartBody> {
    Ok(PartBody::Tool {
        call_id: CallId::try_new("call-1")?,
        tool: name.to_owned(),
        state: Box::new(state),
    })
}

pub(crate) fn tool(
    session: &SessionId,
    message: &MessageId,
    name: &str,
    state: ToolState,
) -> TestResult<Part> {
    Ok(part(session, message, call(name, state)?))
}

pub(crate) fn state(value: Value) -> TestResult<ToolState> {
    Ok(serde_json::from_value(value)?)
}

pub(crate) fn running(input: Value) -> TestResult<ToolState> {
    state(serde_json::json!({ "status": "running", "input": input, "started": 1 }))
}

pub(crate) fn done(input: Value, output: &str, metadata: Value) -> TestResult<ToolState> {
    state(serde_json::json!({
        "status": "completed",
        "input": input,
        "output": output,
        "title": "",
        "metadata": metadata,
        "started": 1,
        "ended": 9
    }))
}

pub(crate) fn failed(input: Value, error: &str, metadata: Value) -> TestResult<ToolState> {
    state(serde_json::json!({
        "status": "error",
        "input": input,
        "error": error,
        "metadata": metadata,
        "started": 1,
        "ended": 9
    }))
}

pub(crate) fn entry(message: impl Into<Message>, parts: Vec<Part>) -> MessageWithParts {
    MessageWithParts {
        message: message.into(),
        parts,
    }
}
