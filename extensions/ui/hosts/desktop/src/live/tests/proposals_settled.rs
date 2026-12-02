//! A proposal settled in the browser: the read that follows clears its
//! card; an accepted one reloads the document's body and raises the landed
//! toast, a rejected one raises the declined toast and reloads nothing, and
//! a pane on a document reads its proposals again on a refresh.

use systemprompt_models::documents::client::DriveProposalDetail;
use systemprompt_ui_views::drive::{PROPOSAL_DECLINED, PROPOSAL_LANDED};
use systemprompt_ui_views::frame::work::WorkIntent;

use super::super::destinations::drive::DriveEffect;
use super::super::work::reduce::refresh_proposals;
use super::super::work::{WorkEffect, WorkEvent, work, work_event};
use super::super::{Effect, LiveApp};
use super::work_pane::{DOCUMENT, document, open_session};

const P1: &str = "11111111-1111-4111-8111-111111111111";
const REVISION: &str = "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f";

fn detail(id: &str, status: &str) -> DriveProposalDetail {
    serde_json::from_value(serde_json::json!({
        "proposal": {
            "id": id,
            "document_id": DOCUMENT,
            "base_revision_id": REVISION,
            "proposed_revision_id": REVISION,
            "proposer": "agent:writer",
            "actor_kind": "agent",
            "status": status,
            "message": "Tighten the intro",
            "created_at": "2026-01-01T00:01:00Z"
        },
        "lines": [],
        "changes": [{ "node": "n1", "kind": "changed", "before": "Old line", "after": "New line" }]
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn read(app: &mut LiveApp, details: Vec<DriveProposalDetail>) {
    work_event(
        app,
        WorkEvent::Proposals {
            document: DOCUMENT.to_owned(),
            result: Ok(details),
        },
    );
}

fn with_open_proposal() -> LiveApp {
    let mut app = open_session();
    work(&mut app, WorkIntent::Open(document()));
    read(&mut app, vec![detail(P1, "open")]);
    app.take_effects();
    app
}

fn cards(app: &LiveApp) -> usize {
    app.work
        .proposals
        .get(DOCUMENT)
        .map_or(0, |held| held.cards.len())
}

fn toasts(app: &LiveApp) -> Vec<String> {
    app.toasts
        .queue
        .shown()
        .iter()
        .map(|t| t.spec.title.clone())
        .collect()
}

fn reloads(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|e| matches!(e, Effect::Drive(DriveEffect::Preview(id)) if id.to_string() == DOCUMENT))
}

#[test]
fn an_accepted_proposal_clears_reloads_the_body_and_says_it_landed() {
    let mut app = with_open_proposal();
    assert_eq!(cards(&app), 1);
    read(&mut app, vec![detail(P1, "accepted")]);
    assert_eq!(cards(&app), 0);
    assert!(reloads(&app.take_effects()));
    assert_eq!(toasts(&app), [PROPOSAL_LANDED]);
}

#[test]
fn a_rejected_proposal_clears_and_says_it_was_declined() {
    let mut app = with_open_proposal();
    read(&mut app, vec![detail(P1, "rejected")]);
    assert_eq!(cards(&app), 0);
    assert!(!reloads(&app.take_effects()));
    assert_eq!(toasts(&app), [PROPOSAL_DECLINED]);
}

#[test]
fn a_proposal_still_open_raises_nothing() {
    let mut app = with_open_proposal();
    read(&mut app, vec![detail(P1, "open")]);
    assert_eq!(cards(&app), 1);
    assert!(!reloads(&app.take_effects()));
    assert!(toasts(&app).is_empty());
}

#[test]
fn a_refresh_reads_the_shown_documents_proposals_again() {
    let mut app = with_open_proposal();
    refresh_proposals(&mut app);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::LoadProposals(id)) if id == DOCUMENT))
    );
}
