//! The requests the dock tests build: questions with their options, and the
//! permission and question asks a session raises.

use serde_json::Value;
use systemprompt_engine::run::{
    CallId, PermissionAsk, PermissionId, Question, QuestionAsk, QuestionId, QuestionOption,
};
use systemprompt_engine::store::SessionId;

use crate::TestResult;

pub(super) fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

pub(super) fn question(text: &str, labels: &[&str], multiple: bool) -> Question {
    Question {
        question: text.to_owned(),
        header: String::new(),
        options: labels
            .iter()
            .map(|label| QuestionOption {
                label: (*label).to_owned(),
                description: String::new(),
            })
            .collect(),
        multiple,
    }
}

pub(super) fn question_ask(
    session: &SessionId,
    questions: Vec<Question>,
) -> TestResult<QuestionAsk> {
    Ok(QuestionAsk {
        id: QuestionId::mint(&crate::IDS),
        session: session.clone(),
        call_id: CallId::try_new("call")?,
        questions,
    })
}

pub(super) fn permission_ask(session: &SessionId, metadata: Value) -> TestResult<PermissionAsk> {
    Ok(PermissionAsk {
        id: PermissionId::mint(&crate::IDS),
        session: session.clone(),
        call_id: CallId::try_new("call")?,
        tool: "shell".to_owned(),
        permission: "shell".to_owned(),
        patterns: strings(&["cargo test"]),
        always: strings(&["cargo *"]),
        title: "cargo test".to_owned(),
        metadata,
        input: Value::Null,
    })
}
