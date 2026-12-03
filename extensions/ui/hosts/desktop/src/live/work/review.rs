//! Accepting or rejecting a proposed change from its card, and who proposed
//! it by name.
//!
//! A press marks its card in flight and queues [`WorkEffect::Review`]; the
//! answer settles the card: landed (the proposals are read again), refused
//! (the credential may not review, so the card falls back to the browser),
//! in conflict, or failed.

use systemprompt_drive::client::DriveClient;
use systemprompt_drive::error::DriveError;
use systemprompt_harness::members::drive::{DriveHandle, DriveWithheld};
use systemprompt_identifiers::{DocumentId, DocumentProposalId, UserId};
use systemprompt_models::documents::client::{DrivePerson, DriveProposalDetail};
use systemprompt_ui_views::drive::{ProposalCard, ProposalState};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::DriveProblem;
use super::super::{Effect, LiveApp};
use super::{WorkEffect, reduce, strings};

/// How the person answers a proposed change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Accept,
    Reject,
}

/// Why a review did not land.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewFailure {
    // Why: the server answered 403 (agent_forbidden): this credential may
    // not review, only a person's own session may.
    Refused,
    Conflict,
    Failed(DriveProblem),
}

// Why: the Drive client that answers a review. A review is a person's act:
// the host designates a person's client here once its sign-in can make one;
// until then it is the one client the host holds.
fn person_client(handle: &DriveHandle) -> Result<DriveClient, DriveWithheld> {
    handle.client()
}

pub(crate) fn failure(error: &DriveError) -> ReviewFailure {
    match error {
        DriveError::AgentRefused { .. } => ReviewFailure::Refused,
        DriveError::Conflict { .. } => ReviewFailure::Conflict,
        other => ReviewFailure::Failed(super::effects::problem(other)),
    }
}

pub(super) async fn answer(
    handle: &DriveHandle,
    (document, proposal): (&str, &str),
    verdict: Verdict,
) -> Result<(), ReviewFailure> {
    let invalid = || ReviewFailure::Failed(super::effects::INVALID);
    let document = DocumentId::try_new(document.to_owned()).map_err(|_| invalid())?;
    let proposal = DocumentProposalId::try_new(proposal.to_owned()).map_err(|_| invalid())?;
    let drive = person_client(handle)
        .map_err(|DriveWithheld| ReviewFailure::Failed(DriveProblem::Withheld))?;
    match verdict {
        Verdict::Accept => drive.accept_proposal(&document, &proposal).await,
        Verdict::Reject => drive.reject_proposal(&document, &proposal, None).await,
    }
    .map(|_| ())
    .map_err(|error| failure(&error))
}

fn card_mut<'a>(
    app: &'a mut LiveApp,
    document: &str,
    proposal: &str,
) -> Option<&'a mut ProposalCard> {
    app.work
        .proposals
        .get_mut(document)?
        .cards
        .iter_mut()
        .find(|c| c.id.as_str() == proposal)
}

// Why: a proposal id belongs to one document, so the card that holds it
// names the document it is answered for, wherever it is shown (centre or
// pane); a card already in flight is not answered twice.
fn document_of(app: &LiveApp, proposal: &str) -> Option<String> {
    app.work
        .proposals
        .iter()
        .find(|(_, held)| held.cards.iter().any(|c| c.id.as_str() == proposal))
        .map(|(document, _)| document.clone())
}

pub fn decide(app: &mut LiveApp, proposal: &RowRef, verdict: Verdict) {
    let Some(document) = document_of(app, &proposal.0) else {
        return;
    };
    let Some(card) = card_mut(app, &document, &proposal.0) else {
        return;
    };
    if card.state.busy() {
        return;
    }
    card.state = match verdict {
        Verdict::Accept => ProposalState::Accepting,
        Verdict::Reject => ProposalState::Rejecting,
    };
    app.push(Effect::Work(WorkEffect::Review {
        document,
        proposal: proposal.0.clone(),
        verdict,
    }));
}

pub fn reviewed(
    app: &mut LiveApp,
    (document, proposal): (&str, &str),
    verdict: Verdict,
    result: Result<(), ReviewFailure>,
) {
    let state = match result {
        Ok(()) => {
            if let Some(card) = card_mut(app, document, proposal) {
                card.state = ProposalState::Open;
            }
            if verdict == Verdict::Accept {
                reduce::reload_preview(app, document);
            }
            super::intents::load_proposals(app, document);
            return;
        },
        Err(ReviewFailure::Refused) => ProposalState::Refused,
        Err(ReviewFailure::Conflict) => ProposalState::Conflict {
            reason: strings::PROPOSAL_CONFLICT.to_owned(),
        },
        Err(ReviewFailure::Failed(problem)) => {
            tracing::debug!(?problem, "a proposal's review did not land");
            ProposalState::Failed {
                reason: strings::PROPOSAL_FAILED.to_owned(),
            }
        },
    };
    if let Some(card) = card_mut(app, document, proposal) {
        card.state = state;
    }
}

// Why: a proposal names who proposed it by an id; the people lookup gives
// the name the card shows, and an id the lookup does not know stays as it is.
pub fn name_proposers(details: &mut [DriveProposalDetail], people: &[DrivePerson]) {
    for detail in details {
        let named = people
            .iter()
            .find(|p| p.user_id.as_str() == detail.proposal.proposer)
            .and_then(|p| p.name.clone().or_else(|| p.email.clone()));
        if let Some(name) = named {
            detail.proposal.proposer = name;
        }
    }
}

pub(super) async fn name_all(
    drive: &DriveClient,
    document: &DocumentId,
    details: &mut [DriveProposalDetail],
) {
    let mut ids: Vec<UserId> = Vec::new();
    for id in details
        .iter()
        .filter_map(|d| UserId::try_new(d.proposal.proposer.clone()).ok())
    {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    match drive.people(&ids, Some(document)).await {
        Ok(people) => name_proposers(details, &people),
        Err(error) => {
            tracing::debug!(%error, "the proposers' names could not be read; the cards show their ids");
        },
    }
}