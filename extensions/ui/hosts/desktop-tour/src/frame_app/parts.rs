//! The parts and tool states the session conversations are built from, on
//! the same fixed clock as their history.

use systemprompt_engine::store::CallId;
use systemprompt_models::session::run::denied;
use systemprompt_models::session::{JsonMap, MessageError, MessageErrorKind, PartBody, ToolState};

use super::history::{NOW, minutes_ago};

pub fn text(s: &str) -> PartBody {
    PartBody::Text {
        text: s.to_owned(),
        synthetic: false,
    }
}

pub fn reasoning(s: &str) -> PartBody {
    PartBody::Reasoning {
        text: s.to_owned(),
        provider_data: None,
    }
}

pub fn obj(pairs: &[(&str, &str)]) -> JsonMap {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).into()))
        .collect()
}

pub fn tool(call: CallId, name: &str, state: ToolState) -> PartBody {
    PartBody::Tool {
        call_id: call,
        tool: name.to_owned(),
        state: Box::new(state),
    }
}

pub fn done(input: JsonMap, output: &str, title: &str, metadata: JsonMap, ms: i64) -> ToolState {
    ToolState::Completed {
        input: input.into(),
        output: output.to_owned(),
        title: title.to_owned(),
        metadata,
        attachments: Vec::new(),
        started: minutes_ago(3),
        ended: minutes_ago(3) + ms,
    }
}

pub fn denied_by(by: &str, input: JsonMap, reason: &str) -> ToolState {
    ToolState::Error {
        input: input.into(),
        error: "denied".to_owned(),
        metadata: obj(&[(denied::KEY, by), (denied::REASON, reason)]),
        started: minutes_ago(1),
        ended: minutes_ago(1),
    }
}

pub fn running(input: JsonMap) -> ToolState {
    ToolState::Running {
        input: input.into(),
        title: None,
        metadata: JsonMap::new(),
        started: NOW - 5_000,
    }
}

pub fn pending(input: JsonMap) -> ToolState {
    ToolState::Pending {
        input: input.into(),
    }
}

pub fn error(kind: MessageErrorKind) -> MessageError {
    MessageError {
        kind,
        message: "The provider returned 503 Service Unavailable".to_owned(),
        status: Some(503),
        retryable: true,
    }
}
