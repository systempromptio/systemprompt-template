//! `drive_propose_edit`: its typed operations, its defaults from the
//! session's working-pane binding, and the receipt it leaves as metadata.

use std::sync::Arc;

use serde_json::json;
use systemprompt_harness::members::drive::{DriveExtension, ProposeOp};
use systemprompt_harness::members::work::{WorkBindings, WorkExtension};
use systemprompt_identifiers::DocumentNodeId;
use systemprompt_models::documents::{ContentAs, EditOp, NodeKind, NodeTarget, QuoteTarget};
use systemprompt_models::work::{DocumentEditReceipt, WorkContext};

use crate::members::assembly::{assemble, member};
use crate::members::drive::support::{
    DOC, FakeInstance, FakeResponse, Gate, REV, USER, applied, context, document_id, revision_id,
    tool_context,
};

const PROPOSAL: &str = "22222222-3333-4444-8555-666666666666";
const PROPOSED: &str = "33333333-4444-4555-8666-777777777777";

fn node() -> NodeTarget {
    NodeTarget::Id(DocumentNodeId::new("n1"))
}

#[test]
fn every_op_keeps_the_document_store_wire_shape() {
    let cases = [
        (
            ProposeOp::ReplaceText {
                node: node(),
                expected_hash: Some("abcd1234".to_owned()),
                text: "new".to_owned(),
            },
            json!({ "op": "replace_text", "node": "n1", "expected_hash": "abcd1234", "text": "new" }),
        ),
        (
            ProposeOp::InsertAfter {
                node: NodeTarget::Find(QuoteTarget {
                    find: "Hola".to_owned(),
                    nth: None,
                    within: None,
                }),
                text: "x".to_owned(),
            },
            json!({ "op": "insert_after", "node": { "find": "Hola" }, "text": "x" }),
        ),
        (
            ProposeOp::Delete {
                node: node(),
                expected_hash: None,
            },
            json!({ "op": "delete", "node": "n1" }),
        ),
        (
            ProposeOp::AppendMarkdown {
                markdown: "## End".to_owned(),
            },
            json!({ "op": "append_markdown", "markdown": "## End" }),
        ),
        (
            ProposeOp::StrReplace {
                old_str: "a".to_owned(),
                new_str: "b".to_owned(),
            },
            json!({ "op": "str_replace", "old_str": "a", "new_str": "b" }),
        ),
    ];
    for (op, wire) in cases {
        assert_eq!(serde_json::to_value(&op).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<ProposeOp>(wire.clone()).unwrap(),
            op
        );
        let store = EditOp::from(op);
        let sent = serde_json::to_value(&store).unwrap();
        assert_eq!(sent["op"], wire["op"]);
        assert_eq!(serde_json::from_value::<EditOp>(sent).unwrap(), store);
    }
    let inserted = EditOp::from(ProposeOp::InsertAfter {
        node: node(),
        text: "x".to_owned(),
    });
    assert_eq!(
        inserted,
        EditOp::InsertAfter {
            node: node(),
            kind: NodeKind::Paragraph,
            text: "x".to_owned(),
            content_as: ContentAs::Text,
        }
    );
    assert!(serde_json::from_value::<ProposeOp>(json!({ "op": "set_html", "html": "" })).is_err());
}

fn proposed() -> serde_json::Value {
    json!({
        "proposal": {
            "id": PROPOSAL, "document_id": DOC, "base_revision_id": REV, "proposed_revision_id": PROPOSED,
            "proposer": USER, "actor_kind": "agent", "status": "open", "created_at": "t"
        },
        "revision": {
            "id": PROPOSED, "document_id": DOC, "parent_revision_id": REV, "content_sha256": "abc",
            "author_user_id": USER, "actor_kind": "agent", "origin_kind": "api", "created_at": "t"
        },
        "superseded": []
    })
}

#[tokio::test]
async fn a_bound_session_proposes_against_its_document_and_answers_a_receipt() {
    let fake = FakeInstance::start(|_| FakeResponse::json(201, &proposed())).await;
    let dir = tempfile::tempdir().unwrap();
    let ctx = context(dir.path(), None);
    let work = Arc::new(WorkExtension::default());
    let drive = Arc::new(DriveExtension::default());
    let assembled = assemble(&ctx, [member(&work), member(&drive)]);
    assembled
        .follow(&applied(&fake.url, "account-1"), &DriveExtension::ID)
        .unwrap();
    let tools = assembled.engine(&DriveExtension::ID).tools();
    let propose = tools
        .iter()
        .find(|tool| tool.tool.name() == "drive_propose_edit")
        .unwrap();
    let gate = Arc::new(Gate::default());
    let call = tool_context(Arc::clone(&gate));
    let bindings: Arc<WorkBindings> = assembled.provided::<WorkBindings>();
    bindings.bind(
        &call.session_id,
        Some(WorkContext::Document {
            id: document_id(DOC),
            title: "Q3 plan".to_owned(),
            revision: Some(revision_id(REV)),
        }),
    );
    let output = propose
        .tool
        .run(
            json!({ "ops": [{ "op": "append_markdown", "markdown": "## End" }] }),
            &call,
        )
        .await
        .unwrap();
    let sent = fake.last();
    assert_eq!(sent.path(), format!("/api/v1/documents/{DOC}/edits"));
    let body = sent.json();
    assert_eq!(body["base_revision"], REV);
    assert_eq!(body["mode"], "propose");
    assert_eq!(
        body["ops"],
        json!([{ "op": "append_markdown", "markdown": "## End" }])
    );
    assert_eq!(
        gate.asked.lock().unwrap()[0].patterns,
        vec![format!("drive_propose_edit {DOC}")]
    );
    let receipt: DocumentEditReceipt = serde_json::from_value(output.metadata).unwrap();
    let DocumentEditReceipt::Proposed {
        document_id: receipt_document,
        proposal_id,
        revision_id: receipt_revision,
    } = receipt
    else {
        panic!("expected a proposal receipt");
    };
    assert_eq!(receipt_document.to_string(), DOC);
    assert_eq!(proposal_id.to_string(), PROPOSAL);
    assert_eq!(receipt_revision.to_string(), PROPOSED);
}

#[tokio::test]
async fn an_unbound_session_without_a_document_is_refused_before_sending() {
    let fake = FakeInstance::start(|_| FakeResponse::json(201, &proposed())).await;
    let dir = tempfile::tempdir().unwrap();
    let ctx = context(dir.path(), None);
    let drive = Arc::new(DriveExtension::default());
    let assembled = assemble(&ctx, [member(&drive)]);
    assembled
        .follow(&applied(&fake.url, "account-1"), &DriveExtension::ID)
        .unwrap();
    let tools = assembled.engine(&DriveExtension::ID).tools();
    let propose = tools
        .iter()
        .find(|tool| tool.tool.name() == "drive_propose_edit")
        .unwrap();
    let gate = Arc::new(Gate::default());
    let refused = propose
        .tool
        .run(
            json!({ "ops": [{ "op": "str_replace", "old_str": "a", "new_str": "b" }] }),
            &tool_context(Arc::clone(&gate)),
        )
        .await;
    assert!(refused.is_err());
    assert!(fake.requests().is_empty());
}

#[tokio::test]
async fn a_named_document_keeps_its_own_base() {
    let fake = FakeInstance::start(|_| FakeResponse::json(201, &proposed())).await;
    let dir = tempfile::tempdir().unwrap();
    let ctx = context(dir.path(), None);
    let work = Arc::new(WorkExtension::default());
    let drive = Arc::new(DriveExtension::default());
    let assembled = assemble(&ctx, [member(&work), member(&drive)]);
    assembled
        .follow(&applied(&fake.url, "account-1"), &DriveExtension::ID)
        .unwrap();
    let tools = assembled.engine(&DriveExtension::ID).tools();
    let propose = tools
        .iter()
        .find(|tool| tool.tool.name() == "drive_propose_edit")
        .unwrap();
    let call = tool_context(Arc::new(Gate::default()));
    work.bindings().bind(
        &call.session_id,
        Some(WorkContext::Document {
            id: document_id("00000000-0000-4000-8000-000000000001"),
            title: "Other".to_owned(),
            revision: Some(revision_id(PROPOSED)),
        }),
    );
    propose
        .tool
        .run(
            json!({ "document_id": DOC, "ops": [{ "op": "delete", "node": "n1", "expected_hash": "abcd1234" }] }),
            &call,
        )
        .await
        .unwrap();
    let sent = fake.last();
    assert_eq!(sent.path(), format!("/api/v1/documents/{DOC}/edits"));
    assert!(sent.json().get("base_revision").is_none());
}
