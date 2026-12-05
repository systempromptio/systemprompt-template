//! The proposals in the working pane: a document edit's receipt reads the
//! document's proposals again and shows the document; the review itself is
//! the browser's.

use serde_json::Value;
use systemprompt_device_members::work::model::DocumentEditReceipt;
use systemprompt_engine::store::{CallId, Change, IdClock, MessageId};
use systemprompt_identifiers::{DocumentId, DocumentProposalId, DocumentRevisionId};
use systemprompt_models::session::{Part, PartBody, ToolState};
use systemprompt_ui_views::frame::work::WorkSubject;

use super::super::Effect;
use super::super::work::reduce::PROPOSE_EDIT;
use super::super::work::{WorkEffect, on_change};
use super::session;
use super::work_pane::{DOCUMENT, open_session};

const P1: &str = "11111111-1111-4111-8111-111111111111";
const REVISION: &str = "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f";

fn receipt_part() -> Part {
    tool_part(&proposed(), Value::Null, "call_7")
}

fn proposed() -> DocumentEditReceipt {
    DocumentEditReceipt::Proposed {
        document_id: DocumentId::try_new(DOCUMENT.to_owned()).unwrap_or_else(|e| panic!("{e}")),
        proposal_id: DocumentProposalId::try_new(P1.to_owned()).unwrap_or_else(|e| panic!("{e}")),
        revision_id: DocumentRevisionId::try_new(REVISION.to_owned())
            .unwrap_or_else(|e| panic!("{e}")),
    }
}

fn tool_part(receipt: &DocumentEditReceipt, input: Value, call: &str) -> Part {
    let Ok(Value::Object(metadata)) = serde_json::to_value(receipt) else {
        panic!("a receipt encodes as an object");
    };
    let clock = IdClock::new();
    let body = PartBody::Tool {
        call_id: CallId::try_new(call.to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: PROPOSE_EDIT.to_owned(),
        state: Box::new(ToolState::Completed {
            input,
            output: "Proposed".to_owned(),
            title: "Proposed an edit".to_owned(),
            metadata,
            attachments: Vec::new(),
            started: 0,
            ended: 0,
        }),
    };
    Part::new(&clock, session(3), MessageId::mint(&clock), body)
}

#[test]
fn a_propose_receipt_reads_the_proposals_and_opens_the_document() {
    let mut app = open_session();
    let part = receipt_part();
    on_change(&mut app, &Change::PartUpdated(part.clone()));
    assert!(app.work.side.open);
    assert!(
        matches!(app.work.pane.current(), Some(WorkSubject::Document { id, .. }) if id == DOCUMENT)
    );
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::LoadProposals(id)) if id == DOCUMENT))
    );
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::WatchDocument(_))))
    );
    on_change(&mut app, &Change::PartUpdated(part));
    assert_eq!(app.take_effects().len(), 0);
}

// Why: a document the turn just made is titled at once from the tool's
// input, before any listing names it.
#[test]
fn a_created_document_opens_titled_by_the_tools_input() {
    let mut app = open_session();
    let receipt = DocumentEditReceipt::Created {
        document_id: DocumentId::try_new(DOCUMENT.to_owned()).unwrap_or_else(|e| panic!("{e}")),
        revision_id: DocumentRevisionId::try_new(REVISION.to_owned())
            .unwrap_or_else(|e| panic!("{e}")),
    };
    let input = serde_json::json!({ "name": "Walk notes.md", "kind": "markdown" });
    on_change(
        &mut app,
        &Change::PartUpdated(tool_part(&receipt, input, "call_8")),
    );
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::Document { id, title }) if id == DOCUMENT && title == "Walk notes.md"
    ));
}
