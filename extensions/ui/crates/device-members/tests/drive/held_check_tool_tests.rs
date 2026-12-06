//! A Drive write is checked with the instance before its owner is asked.
//!
//! The check names the held write, a refusal is the tool's refusal of that
//! write, a `204` lets the ask go ahead, and a check that cannot be made (an
//! unexpected answer, an unreachable instance) refuses the ask.

use std::sync::Arc;

use serde_json::{Value, json};
use systemprompt::engine::tools::{Tool, ToolError};
use systemprompt_device_members::drive::DriveExtension;

use crate::assembly::{assemble, member};
use crate::drive::support::{DOC, FakeInstance, FakeResponse, applied, context};

const CHECK: &str = "/api/v1/documents/held-writes/check";
const UNREACHABLE: &str = "http://127.0.0.1:9";

fn held_trash() -> Value {
    json!({ "op": "trash", "document_id": DOC })
}

async fn check_at(url: &str, name: &str, held: &Value) -> Result<(), ToolError> {
    let dir = tempfile::tempdir().unwrap();
    let ctx = context(dir.path(), None);
    let drive = Arc::new(DriveExtension::default());
    let assembled = assemble(&ctx, [member(&drive)]);
    assembled
        .follow(&applied(url, "account-1"), &DriveExtension::ID)
        .unwrap();
    let tools = assembled.engine(&DriveExtension::ID).tools();
    let tool: &Arc<dyn Tool> = &tools
        .iter()
        .find(|tool| tool.tool.name() == name)
        .unwrap()
        .tool;
    tool.check_held(held).await
}

async fn check(reply: FakeResponse) -> (FakeInstance, Result<(), ToolError>) {
    let fake = FakeInstance::start(move |_| reply.clone()).await;
    let result = check_at(&fake.url, "drive_trash", &held_trash()).await;
    (fake, result)
}

fn failure_message(result: Result<(), ToolError>) -> String {
    match result {
        Err(ToolError::Failed { message, .. }) => message,
        other => panic!("expected a failure, got {other:?}"),
    }
}

#[tokio::test]
async fn a_passed_check_lets_the_ask_go_ahead_and_names_the_held_write() {
    let (fake, result) = check(FakeResponse::status(204)).await;
    result.unwrap();
    let sent = fake.last();
    assert_eq!(sent.method(), "POST");
    assert_eq!(sent.path(), CHECK);
    assert_eq!(sent.json(), held_trash());
    assert!(sent.header("x-held-call").is_none());
}

#[tokio::test]
async fn a_refused_check_is_the_tools_refusal_of_the_write() {
    let refusal = FakeResponse::json(403, &json!({ "error_key": "agent_forbidden" }));
    let (_fake, result) = check(refusal).await;
    let message = failure_message(result);
    assert!(message.contains("ask the user to trash it"), "{message}");
}

#[tokio::test]
async fn an_unexpected_answer_refuses_the_ask() {
    let (_fake, result) = check(FakeResponse::json(200, &json!({}))).await;
    assert!(result.is_err());
    let (_fake, result) = check(FakeResponse::status(503)).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn an_unreachable_instance_refuses_the_ask() {
    assert!(
        check_at(UNREACHABLE, "drive_trash", &held_trash())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_held_input_that_is_no_drive_write_is_refused_unsent() {
    let (fake, _) = check(FakeResponse::status(204)).await;
    let result = check_at(&fake.url, "drive_trash", &json!({ "op": "shred" })).await;
    assert!(result.is_err());
    assert_eq!(fake.requests().len(), 1);
}
