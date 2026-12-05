//! The Drive's trash, rename and move tools: each asks the gate under its own
//! name and the document it touches, sends the one instance call, and says a
//! refusal as something to leave to the person.

use std::sync::Arc;

use serde_json::{Value, json};
use systemprompt_engine::tools::ToolError;
use systemprompt_harness::members::drive::DriveExtension;

use crate::members::assembly::{assemble, member};
use crate::members::drive::fixtures::{FOLDER, document};
use crate::members::drive::support::{
    DOC, FakeInstance, FakeResponse, Gate, applied, context, tool_context,
};

struct Ran {
    fake: FakeInstance,
    gate: Arc<Gate>,
    result: Result<String, ToolError>,
}

async fn run(name: &str, reply: FakeResponse, input: Value) -> Ran {
    let fake = FakeInstance::start(move |_| reply.clone()).await;
    let dir = tempfile::tempdir().unwrap();
    let ctx = context(dir.path(), None);
    let drive = Arc::new(DriveExtension::default());
    let assembled = assemble(&ctx, [member(&drive)]);
    assembled
        .follow(&applied(&fake.url, "account-1"), &DriveExtension::ID)
        .unwrap();
    let tools = assembled.engine(&DriveExtension::ID).tools();
    let tool = tools.iter().find(|tool| tool.tool.name() == name).unwrap();
    let gate = Arc::new(Gate::default());
    let result = tool
        .tool
        .run(input, &tool_context(Arc::clone(&gate)))
        .await
        .map(|output| output.output);
    Ran { fake, gate, result }
}

fn refusal(key: &str) -> FakeResponse {
    FakeResponse::json(403, &json!({ "error_key": key }))
}

fn failure_message(result: Result<String, ToolError>) -> String {
    match result {
        Err(ToolError::Failed { message, .. }) => message,
        other => panic!("expected a failure, got {other:?}"),
    }
}

#[tokio::test]
async fn trash_asks_for_the_document_and_says_it_can_be_restored() {
    let ran = run(
        "drive_trash",
        FakeResponse::status(204),
        json!({ "document_id": DOC }),
    )
    .await;
    let text = ran.result.unwrap();
    assert!(text.contains("trash"), "{text}");
    assert!(text.contains("restore"), "{text}");
    let sent = ran.fake.last();
    assert_eq!(sent.method(), "DELETE");
    assert_eq!(sent.path(), format!("/api/v1/documents/{DOC}"));
    let asked = ran.gate.asked.lock().unwrap();
    assert_eq!(asked[0].permission, "drive");
    assert_eq!(asked[0].patterns, vec![format!("drive_trash {DOC}")]);
    assert_eq!(asked[0].always, vec!["drive_trash *".to_owned()]);
}

#[tokio::test]
async fn an_agent_refused_trash_is_left_to_the_user() {
    let ran = run(
        "drive_trash",
        refusal("agent_forbidden"),
        json!({ "document_id": DOC }),
    )
    .await;
    let message = failure_message(ran.result);
    assert!(message.contains("ask the user to trash it"), "{message}");
}

#[tokio::test]
async fn rename_sends_the_name_and_answers_the_new_one() {
    let ran = run(
        "drive_rename",
        FakeResponse::json(200, &document()),
        json!({ "document_id": DOC, "name": "Plan" }),
    )
    .await;
    assert!(ran.result.unwrap().contains("\"Plan\""));
    let sent = ran.fake.last();
    assert_eq!(sent.method(), "PATCH");
    assert_eq!(sent.json(), json!({ "name": "Plan" }));
    let asked = ran.gate.asked.lock().unwrap();
    assert_eq!(asked[0].patterns, vec![format!("drive_rename {DOC}")]);
}

#[tokio::test]
async fn a_suggest_only_rename_does_not_ask_for_a_proposal() {
    let ran = run(
        "drive_rename",
        refusal("agent_suggest_only"),
        json!({ "document_id": DOC, "name": "Plan" }),
    )
    .await;
    let message = failure_message(ran.result);
    assert!(message.contains("ask the user to rename it"), "{message}");
    assert!(!message.contains("proposal"), "{message}");
}

#[tokio::test]
async fn a_blank_name_is_not_sent() {
    let ran = run(
        "drive_rename",
        FakeResponse::json(200, &document()),
        json!({ "document_id": DOC, "name": "  " }),
    )
    .await;
    assert!(failure_message(ran.result).contains("needs a name"));
    assert!(ran.fake.requests().is_empty());
}

#[tokio::test]
async fn move_names_the_folder_or_the_root() {
    let ran = run(
        "drive_move",
        FakeResponse::json(200, &document()),
        json!({ "document_id": DOC, "folder_id": FOLDER }),
    )
    .await;
    assert!(ran.result.unwrap().contains(FOLDER));
    assert_eq!(ran.fake.last().json(), json!({ "folder_id": FOLDER }));
    assert_eq!(
        ran.gate.asked.lock().unwrap()[0].patterns,
        vec![format!("drive_move {DOC}")]
    );
    let ran = run(
        "drive_move",
        FakeResponse::json(200, &document()),
        json!({ "document_id": DOC }),
    )
    .await;
    assert!(ran.result.unwrap().contains("root"));
    assert_eq!(ran.fake.last().json(), json!({ "folder_id": null }));
}

#[tokio::test]
async fn a_refused_move_is_left_to_the_user() {
    let ran = run(
        "drive_move",
        refusal("agent_forbidden"),
        json!({ "document_id": DOC }),
    )
    .await;
    assert!(failure_message(ran.result).contains("ask the user to move it"));
}
