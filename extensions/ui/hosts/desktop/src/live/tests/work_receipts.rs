//! A Drive tool's receipt in the working pane: a finished `drive_create`
//! opens the document it made and reads the Drive's list again, a
//! `drive_propose_edit` still reads the proposals, and a failed or a
//! receipt-less part changes nothing.

use serde_json::{Map, Value, json};
use systemprompt_engine::store::{CallId, Change, IdClock, MessageId};
use systemprompt_models::session::{Part, PartBody, ToolState};
use systemprompt_ui_views::frame::work::WorkSubject;

use super::super::destinations::drive::{DriveEffect, ID};
use super::super::work::reduce::PROPOSE_EDIT;
use super::super::work::{WorkEffect, on_change};
use super::super::{Effect, Event, LiveApp};
use super::session;
use super::work_pane::{DOCUMENT, open_session};

const REVISION: &str = "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f";
const PROPOSAL: &str = "11111111-1111-4111-8111-111111111111";

fn admitted() -> LiveApp {
    let mut app = open_session();
    app.on(Event::Enabled(Some(
        std::iter::once(&ID).map(|id| (*id).to_owned()).collect(),
    )));
    app.take_effects();
    app
}

fn object(value: Value) -> Map<String, Value> {
    let Value::Object(map) = value else {
        panic!("a receipt encodes as an object");
    };
    map
}

fn part(call: &str, tool: &str, state: ToolState) -> Part {
    let clock = IdClock::new();
    let body = PartBody::Tool {
        call_id: CallId::try_new(call.to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: tool.to_owned(),
        state: Box::new(state),
    };
    Part::new(&clock, session(3), MessageId::mint(&clock), body)
}

fn finished(call: &str, tool: &str, metadata: Map<String, Value>) -> Part {
    part(
        call,
        tool,
        ToolState::Completed {
            input: Value::Null,
            output: "Done".to_owned(),
            title: "Done".to_owned(),
            metadata,
            attachments: Vec::new(),
            started: 0,
            ended: 0,
        },
    )
}

fn created() -> Map<String, Value> {
    object(json!({ "outcome": "created", "document_id": DOCUMENT, "revision_id": REVISION }))
}

fn shows_document(app: &LiveApp) -> bool {
    matches!(app.work.pane.current(), Some(WorkSubject::Document { id, .. }) if id == DOCUMENT)
}

fn reloads_list(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|e| matches!(e, Effect::Drive(DriveEffect::Documents { .. })))
}

#[test]
fn a_created_document_opens_in_the_pane_and_the_list_is_read_again() {
    let mut app = admitted();
    let made = finished("call_1", "drive_create", created());
    on_change(&mut app, &Change::PartUpdated(made.clone()));
    assert!(app.work.side.open);
    assert!(shows_document(&app));
    let effects = app.take_effects();
    assert!(reloads_list(&effects));
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Drive(DriveEffect::Folders)))
    );
    on_change(&mut app, &Change::PartUpdated(made));
    assert_eq!(app.take_effects().len(), 0);
}

#[test]
fn a_proposed_edit_still_reads_the_proposals_and_the_list() {
    let mut app = admitted();
    let receipt = object(json!({
        "outcome": "proposed",
        "document_id": DOCUMENT,
        "proposal_id": PROPOSAL,
        "revision_id": REVISION
    }));
    on_change(
        &mut app,
        &Change::PartUpdated(finished("call_2", PROPOSE_EDIT, receipt)),
    );
    assert!(shows_document(&app));
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::LoadProposals(id)) if id == DOCUMENT))
    );
    assert!(reloads_list(&effects));
}

#[test]
fn a_failed_or_receipt_less_part_changes_nothing() {
    let mut app = admitted();
    let failed = part(
        "call_3",
        "drive_create",
        ToolState::Error {
            input: Value::Null,
            error: "refused".to_owned(),
            metadata: created(),
            started: 0,
            ended: 0,
        },
    );
    let bare = finished("call_4", "drive_create", Map::new());
    let other = finished("call_5", "web_fetch", created());
    for part in [failed, bare, other] {
        on_change(&mut app, &Change::PartUpdated(part));
        assert!(!shows_document(&app));
        assert!(!reloads_list(&app.take_effects()));
    }
}
