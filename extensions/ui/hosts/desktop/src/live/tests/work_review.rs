//! A proposed change answered from its card in the working pane: Accept and
//! Reject mark the card in flight and queue the review; a landed answer reads
//! the proposals again; a refused one (the credential may not review) leaves
//! the card on its browser fallback, which a re-read keeps; a conflict and a
//! failure keep the card open with their reason. A proposer is named by the
//! people lookup, and the pane's menu opens the document in the Drive.

use systemprompt_drive::error::DriveError;
use systemprompt_models::documents::client::{DrivePerson, DriveProposalDetail};
use systemprompt_ui_views::drive::workspace::WorkspaceIntent;
use systemprompt_ui_views::drive::{DriveIntent, ProposalState};
use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::{DriveProblem, ID, intent as drive_intent};
use super::super::drive::ui::workspace_intent;
use super::super::work::review::{ProposalVerdict, ReviewFailure, failure, name_proposers};
use super::super::work::{WorkEffect, WorkEvent, work, work_event};
use super::super::{Effect, Event, LiveApp, Page};
use super::work_pane::{DOCUMENT, document, open_session};

const P1: &str = "11111111-1111-4111-8111-111111111111";
const REVISION: &str = "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f";
const ANA: &str = "u-ana";

fn detail(proposer: &str) -> DriveProposalDetail {
    serde_json::from_value(serde_json::json!({
        "proposal": {
            "id": P1,
            "document_id": DOCUMENT,
            "base_revision_id": REVISION,
            "proposed_revision_id": REVISION,
            "proposer": proposer,
            "actor_kind": "agent",
            "status": "open",
            "message": "Tighten the intro",
            "created_at": "2026-01-01T00:01:00Z"
        },
        "lines": [],
        "changes": [{ "node": "n1", "kind": "changed", "before": "Old line", "after": "New line" }]
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn with_card() -> LiveApp {
    let mut app = open_session();
    work(&mut app, WorkIntent::Open(document()));
    work_event(
        &mut app,
        WorkEvent::Proposals {
            document: DOCUMENT.to_owned(),
            result: Ok(vec![detail(ANA)]),
        },
    );
    app.take_effects();
    app
}

fn state(app: &LiveApp) -> ProposalState {
    let Some(card) = app
        .work
        .proposals
        .get(DOCUMENT)
        .and_then(|held| held.cards.first())
    else {
        panic!("the card is gone");
    };
    card.state.clone()
}

fn answered(app: &mut LiveApp, verdict: ProposalVerdict, result: Result<(), ReviewFailure>) {
    work_event(
        app,
        WorkEvent::Reviewed {
            document: DOCUMENT.to_owned(),
            proposal: P1.to_owned(),
            verdict,
            result,
        },
    );
}

fn reviews(effects: &[Effect]) -> Vec<ProposalVerdict> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Work(WorkEffect::Review { verdict, .. }) => Some(*verdict),
            _ => None,
        })
        .collect()
}

#[test]
fn accept_and_reject_mark_the_card_in_flight_and_queue_one_review() {
    let mut app = with_card();
    drive_intent(&mut app, DriveIntent::AcceptProposal(RowRef(P1.to_owned())));
    assert_eq!(state(&app), ProposalState::Accepting);
    assert_eq!(reviews(&app.take_effects()), [ProposalVerdict::Accept]);
    drive_intent(&mut app, DriveIntent::RejectProposal(RowRef(P1.to_owned())));
    assert_eq!(
        state(&app),
        ProposalState::Accepting,
        "a card in flight is not answered twice"
    );
    assert_eq!(reviews(&app.take_effects()), Vec::<ProposalVerdict>::new());
}

#[test]
fn a_refused_accept_leaves_the_card_on_its_browser_fallback_even_after_a_re_read() {
    let mut app = with_card();
    drive_intent(&mut app, DriveIntent::AcceptProposal(RowRef(P1.to_owned())));
    app.take_effects();
    answered(
        &mut app,
        ProposalVerdict::Accept,
        Err(ReviewFailure::Refused),
    );
    assert_eq!(state(&app), ProposalState::Refused);
    work_event(
        &mut app,
        WorkEvent::Proposals {
            document: DOCUMENT.to_owned(),
            result: Ok(vec![detail(ANA)]),
        },
    );
    assert_eq!(state(&app), ProposalState::Refused);
}

#[test]
fn a_person_session_newly_held_offers_a_refused_card_again() {
    let mut app = with_card();
    answered(
        &mut app,
        ProposalVerdict::Accept,
        Err(ReviewFailure::Refused),
    );
    work_event(&mut app, WorkEvent::PersonHeld(false));
    assert_eq!(state(&app), ProposalState::Refused);
    work_event(&mut app, WorkEvent::PersonHeld(true));
    assert_eq!(state(&app), ProposalState::Open);
}

#[test]
fn a_landed_answer_reads_the_proposals_again() {
    let mut app = with_card();
    drive_intent(&mut app, DriveIntent::RejectProposal(RowRef(P1.to_owned())));
    assert_eq!(state(&app), ProposalState::Rejecting);
    app.take_effects();
    answered(&mut app, ProposalVerdict::Reject, Ok(()));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::LoadProposals(id)) if id == DOCUMENT))
    );
}

#[test]
fn a_conflict_and_a_failure_keep_the_card_open_with_their_reason() {
    let mut app = with_card();
    answered(
        &mut app,
        ProposalVerdict::Accept,
        Err(ReviewFailure::Conflict),
    );
    assert!(matches!(state(&app), ProposalState::Conflict { .. }));
    answered(
        &mut app,
        ProposalVerdict::Accept,
        Err(ReviewFailure::Failed(DriveProblem::Withheld)),
    );
    assert!(matches!(state(&app), ProposalState::Failed { .. }));
    drive_intent(&mut app, DriveIntent::AcceptProposal(RowRef(P1.to_owned())));
    assert_eq!(
        reviews(&app.take_effects()),
        [ProposalVerdict::Accept],
        "a failed card can be tried again"
    );
}

#[test]
fn a_proposer_is_named_by_the_people_lookup_and_an_unknown_one_keeps_its_id() {
    let people: Vec<DrivePerson> = serde_json::from_value(serde_json::json!([
        { "user_id": ANA, "name": "Ana Silva" }
    ]))
    .unwrap_or_else(|e| panic!("{e}"));
    let mut details = vec![detail(ANA), detail("u-unknown")];
    name_proposers(&mut details, &people);
    assert_eq!(details[0].proposal.proposer, "Ana Silva");
    assert_eq!(details[1].proposal.proposer, "u-unknown");
}

#[test]
fn the_panes_menu_opens_and_open_in_the_drive_moves_the_document_to_the_centre() {
    let mut app = with_card();
    workspace_intent(&mut app, WorkspaceIntent::ToggleMore);
    assert!(app.drive.ui.workspace.more);
    workspace_intent(&mut app, WorkspaceIntent::ToggleDrawer);
    assert!(!app.drive.ui.workspace.more, "a choice closes the menu");
    assert!(app.drive.ui.workspace.info, "Info shows the drawer page");
    app.on(Event::Enabled(Some(vec![ID.to_owned()])));
    workspace_intent(&mut app, WorkspaceIntent::OpenInDrive);
    assert_eq!(app.page, Page::Section(DestinationView::Drive));
    assert!(!app.work.side.open, "the pane lets the document go");
}

#[test]
fn a_landed_answer_frees_the_card_so_a_failed_re_read_cannot_leave_it_stuck() {
    let mut app = with_card();
    drive_intent(&mut app, DriveIntent::AcceptProposal(RowRef(P1.to_owned())));
    app.take_effects();
    answered(&mut app, ProposalVerdict::Accept, Ok(()));
    assert_eq!(state(&app), ProposalState::Open);
}

#[test]
fn a_plain_forbidden_is_a_failure_not_a_trip_to_the_browser() {
    let forbidden = failure(&DriveError::Forbidden {
        endpoint: "accept",
        error_key: None,
    });
    assert!(
        matches!(forbidden, ReviewFailure::Failed(_)),
        "{forbidden:?}"
    );
}

#[test]
fn the_menu_closes_by_its_own_intent_and_never_reopens_by_it() {
    let mut app = with_card();
    workspace_intent(&mut app, WorkspaceIntent::ToggleMore);
    assert!(app.drive.ui.workspace.more);
    workspace_intent(&mut app, WorkspaceIntent::CloseMore);
    assert!(!app.drive.ui.workspace.more);
    workspace_intent(&mut app, WorkspaceIntent::CloseMore);
    assert!(!app.drive.ui.workspace.more);
}
