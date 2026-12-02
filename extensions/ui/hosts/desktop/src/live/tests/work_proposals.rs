//! The proposals in the working pane: a document edit's receipt reads the
//! document's proposals again and shows the document, an accept is drawn in
//! flight and clears on success or shows the conflict on a stale base, and
//! Accept all goes oldest first and stops at the first conflict.

use serde_json::Value;
use systemprompt_engine::store::{CallId, Change, IdClock, MessageId, Part, PartBody, ToolState};
use systemprompt_identifiers::{DocumentId, DocumentProposalId, DocumentRevisionId};
use systemprompt_models::documents::client::DriveProposalDetail;
use systemprompt_models::work::DocumentEditReceipt;
use systemprompt_ui_views::drive::ProposalState;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};

use super::super::destinations::drive::DriveEffect;
use super::super::work::effects::ResolveProblem;
use super::super::work::reduce::PROPOSE_EDIT;
use super::super::work::{WorkEffect, WorkEvent, on_change, work, work_event};
use super::super::{Effect, LiveApp};
use super::session;
use super::work_pane::{DOCUMENT, document, open_session};

const P1: &str = "11111111-1111-4111-8111-111111111111";
const P2: &str = "22222222-2222-4222-8222-222222222222";
const P3: &str = "33333333-3333-4333-8333-333333333333";
const REVISION: &str = "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f";

fn detail(id: &str, minute: u32) -> DriveProposalDetail {
    serde_json::from_value(serde_json::json!({
        "proposal": {
            "id": id,
            "document_id": DOCUMENT,
            "base_revision_id": REVISION,
            "proposed_revision_id": REVISION,
            "proposer": "agent:writer",
            "actor_kind": "agent",
            "status": "open",
            "message": "Tighten the intro",
            "created_at": format!("2026-01-01T00:{minute:02}:00Z")
        },
        "lines": [],
        "changes": [{ "node": "n1", "kind": "changed", "before": "Old line", "after": "New line" }]
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn with_proposals(ids: &[&str]) -> LiveApp {
    let mut app = open_session();
    work(&mut app, WorkIntent::Open(document()));
    let details = ids
        .iter()
        .zip(1u32..)
        .map(|(id, minute)| detail(id, minute))
        .collect();
    work_event(
        &mut app,
        WorkEvent::Proposals {
            document: DOCUMENT.to_owned(),
            result: Ok(details),
        },
    );
    app.take_effects();
    app
}

fn state_of(app: &LiveApp, id: &str) -> Option<ProposalState> {
    app.work
        .proposals
        .get(DOCUMENT)?
        .cards
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.state.clone())
}

fn resolves(effects: &[Effect]) -> Vec<String> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Work(WorkEffect::ResolveProposal {
                proposal,
                accept: true,
                ..
            }) => Some(proposal.clone()),
            _ => None,
        })
        .collect()
}

fn answer(app: &mut LiveApp, id: &str, result: Result<(), ResolveProblem>) {
    work_event(
        app,
        WorkEvent::ProposalResolved {
            document: DOCUMENT.to_owned(),
            proposal: id.to_owned(),
            accept: true,
            result,
        },
    );
}

fn receipt_part() -> Part {
    let receipt = DocumentEditReceipt::Proposed {
        document_id: DocumentId::try_new(DOCUMENT.to_owned()).unwrap_or_else(|e| panic!("{e}")),
        proposal_id: DocumentProposalId::try_new(P1.to_owned()).unwrap_or_else(|e| panic!("{e}")),
        revision_id: DocumentRevisionId::try_new(REVISION.to_owned())
            .unwrap_or_else(|e| panic!("{e}")),
    };
    let Ok(Value::Object(metadata)) = serde_json::to_value(&receipt) else {
        panic!("a receipt encodes as an object");
    };
    let clock = IdClock::new();
    let body = PartBody::Tool {
        call_id: CallId::try_new("call_7".to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: PROPOSE_EDIT.to_owned(),
        state: Box::new(ToolState::Completed {
            input: Value::Null,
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
    assert!(app.take_effects().is_empty());
}

#[test]
fn an_accept_is_busy_then_clears_on_success() {
    let mut app = with_proposals(&[P1]);
    assert_eq!(state_of(&app, P1), Some(ProposalState::Open));
    work(&mut app, WorkIntent::AcceptProposal(P1.to_owned()));
    assert_eq!(state_of(&app, P1), Some(ProposalState::Accepting));
    assert_eq!(resolves(&app.take_effects()), [P1]);
    work(&mut app, WorkIntent::AcceptProposal(P1.to_owned()));
    assert_eq!(resolves(&app.take_effects()).len(), 0);
    answer(&mut app, P1, Ok(()));
    assert_eq!(state_of(&app, P1), None);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Drive(DriveEffect::Preview(_))))
    );
}

#[test]
fn an_accept_on_a_stale_base_shows_the_conflict() {
    let mut app = with_proposals(&[P1]);
    work(&mut app, WorkIntent::AcceptProposal(P1.to_owned()));
    answer(
        &mut app,
        P1,
        Err(ResolveProblem::Conflict("the document moved on".to_owned())),
    );
    assert_eq!(
        state_of(&app, P1),
        Some(ProposalState::Conflict {
            reason: "the document moved on".to_owned()
        })
    );
}

#[test]
fn accept_all_goes_oldest_first_and_stops_at_a_conflict() {
    let mut app = with_proposals(&[P1, P2, P3]);
    work(
        &mut app,
        WorkIntent::AcceptAllProposals {
            document: DOCUMENT.to_owned(),
        },
    );
    assert_eq!(resolves(&app.take_effects()), [P1]);
    assert_eq!(state_of(&app, P2), Some(ProposalState::Open));
    answer(&mut app, P1, Ok(()));
    assert_eq!(resolves(&app.take_effects()), [P2]);
    answer(
        &mut app,
        P2,
        Err(ResolveProblem::Conflict("stale base".to_owned())),
    );
    assert_eq!(resolves(&app.take_effects()).len(), 0);
    assert!(matches!(
        state_of(&app, P2),
        Some(ProposalState::Conflict { .. })
    ));
    assert_eq!(state_of(&app, P3), Some(ProposalState::Open));
    work(
        &mut app,
        WorkIntent::ReloadProposals {
            document: DOCUMENT.to_owned(),
        },
    );
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::LoadProposals(_))))
    );
}
