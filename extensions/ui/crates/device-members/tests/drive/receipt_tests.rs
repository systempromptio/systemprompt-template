//! The receipts the Drive tools other than `drive_propose_edit` leave as
//! metadata: a created document names itself and its first revision, a
//! comment names its document.

use std::sync::Arc;

use serde_json::json;
use systemprompt_harness::members::drive::DriveExtension;
use systemprompt_models::work::DocumentEditReceipt;

use crate::members::assembly::{assemble, member};
use crate::members::drive::support::{
    DOC, FakeInstance, FakeResponse, Gate, REV, USER, applied, context, tool_context,
};

const COMMENT: &str = "44444444-5555-4666-8777-888888888888";

fn created() -> serde_json::Value {
    json!({
        "document": {
            "id": DOC, "name": "Q3 plan", "format": "markdown", "mime_type": "text/markdown",
            "head_revision_id": REV, "owner_user_id": USER, "created_at": "t", "updated_at": "t"
        },
        "revision": {
            "id": REV, "document_id": DOC, "content_sha256": "abc", "author_user_id": USER,
            "actor_kind": "agent", "origin_kind": "api", "created_at": "t"
        }
    })
}

fn comment() -> serde_json::Value {
    json!({ "id": COMMENT, "author_user_id": USER, "body": "Check this", "created_at": "t" })
}

async fn run(name: &str, reply: serde_json::Value, input: serde_json::Value) -> serde_json::Value {
    let fake = FakeInstance::start(move |_| FakeResponse::json(201, &reply)).await;
    let dir = tempfile::tempdir().unwrap();
    let ctx = context(dir.path(), None);
    let drive = Arc::new(DriveExtension::default());
    let assembled = assemble(&ctx, [member(&drive)]);
    assembled
        .follow(&applied(&fake.url, "account-1"), &DriveExtension::ID)
        .unwrap();
    let tools = assembled.engine(&DriveExtension::ID).tools();
    let tool = tools.iter().find(|tool| tool.tool.name() == name).unwrap();
    let output = tool
        .tool
        .run(input, &tool_context(Arc::new(Gate::default())))
        .await
        .unwrap();
    output.metadata
}

#[tokio::test]
async fn a_created_document_answers_a_receipt_naming_it() {
    let metadata = run("drive_create", created(), json!({ "name": "Q3 plan" })).await;
    assert_eq!(metadata["outcome"], "created");
    let receipt: DocumentEditReceipt = serde_json::from_value(metadata).unwrap();
    let DocumentEditReceipt::Created {
        document_id,
        revision_id,
    } = &receipt
    else {
        panic!("expected a created receipt");
    };
    assert_eq!(document_id.to_string(), DOC);
    assert_eq!(revision_id.to_string(), REV);
    assert_eq!(receipt.document_id().to_string(), DOC);
    assert!(receipt.proposal_id().is_none());
}

#[tokio::test]
async fn a_comment_answers_a_receipt_naming_its_document() {
    let metadata = run(
        "drive_comment",
        comment(),
        json!({ "document_id": DOC, "node": "n1", "body": "Check this" }),
    )
    .await;
    let receipt: DocumentEditReceipt = serde_json::from_value(metadata).unwrap();
    let DocumentEditReceipt::Commented {
        document_id,
        comment_id,
    } = receipt
    else {
        panic!("expected a comment receipt");
    };
    assert_eq!(document_id.to_string(), DOC);
    assert_eq!(comment_id.to_string(), COMMENT);
}
