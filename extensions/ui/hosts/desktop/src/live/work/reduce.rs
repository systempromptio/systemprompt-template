//! How the working pane takes in what the services and the store report:
//! the open session's artifacts as they are written and removed (a new one
//! from the running turn opens in the pane), a document edit's receipt
//! (its proposals read again and the document shown), the proposals read,
//! a decision's answer, and the open document's live channel. Every Drive
//! tool that names a document leaves a receipt: the document opens in the
//! pane and the Drive's list is read again.

use std::collections::HashMap;

use chrono::Utc;
use systemprompt_engine::store::{Artifact, Change, Part, PartBody, ToolState};
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::client::{DocumentLiveEvent, DriveProposalDetail};
use systemprompt_models::work::DocumentEditReceipt;
use systemprompt_ui_views::drive::ProposalState;
use systemprompt_ui_views::frame::work::WorkSubject;

use super::super::destinations::drive::{DriveEffect, DriveProblem, read as read_drive, words};
use super::super::edits::proposals::{OPEN, settle};
use super::super::{Effect, LiveApp, OpenSession};
use super::effects::ResolveProblem;
use super::intents::{accept_next, load_proposals, open};
use super::state::ProposalsLoad;
use super::{WorkEvent, convert, follow, strings};

// Why: the Drive tool whose receipt is a proposal; every tool named with
// [`DRIVE_TOOL`] may carry a [`DocumentEditReceipt`].
pub const PROPOSE_EDIT: &str = "drive_propose_edit";
pub const DRIVE_TOOL: &str = "drive_";

pub(in super::super) fn title_of(app: &LiveApp, document: &str) -> String {
    let open = app
        .drive
        .open
        .as_ref()
        .filter(|o| o.id.to_string() == document)
        .map(|o| o.name.clone());
    let listed = || {
        let items = app
            .drive
            .browse
            .documents
            .ready()
            .unwrap_or(&app.drive.held);
        items
            .iter()
            .find(|i| i.id.to_string() == document)
            .map(|i| i.name.clone())
    };
    open.or_else(listed)
        .unwrap_or_else(|| strings::DOCUMENT.to_owned())
}

pub(in super::super) fn reload_preview(app: &mut LiveApp, document: &str) {
    let Some(id) = app.drive.open.as_ref().map(|o| o.id.clone()) else {
        return;
    };
    if DocumentId::try_new(document.to_owned()).is_ok_and(|asked| asked == id) {
        app.push(Effect::Drive(DriveEffect::Preview(id)));
    }
}

fn artifact_changed(app: &mut LiveApp, artifact: &Artifact) {
    let view = convert::artifact_view(artifact);
    let fresh = artifact.version == 1 && !app.work.artifacts.contains_key(&view.id);
    let running = app.open.as_ref().is_some_and(OpenSession::is_busy);
    let subject = WorkSubject::Artifact {
        id: view.id.clone(),
        title: view.title.clone(),
    };
    app.work.hold(view);
    if fresh && running {
        open(app, subject);
    }
}

// JSON: a completed tool's metadata is the store's map; the receipt is the
// typed struct the Drive tool wrote into it.
fn receipt_of(part: &Part) -> Option<(String, DocumentEditReceipt)> {
    let PartBody::Tool {
        call_id,
        tool,
        state,
    } = &part.body
    else {
        return None;
    };
    if !tool.starts_with(DRIVE_TOOL) {
        return None;
    }
    let ToolState::Completed { metadata, .. } = state.as_ref() else {
        return None;
    };
    let receipt = serde_json::from_value(serde_json::Value::Object(metadata.clone())).ok()?;
    Some((call_id.to_string(), receipt))
}

fn edit_receipt(app: &mut LiveApp, part: &Part) {
    let Some((call, receipt)) = receipt_of(part) else {
        return;
    };
    if !app.work.receipts.insert(call) {
        return;
    }
    read_drive(app);
    let document = receipt.document_id().to_string();
    let showing = matches!(app.work.pane.current(), Some(WorkSubject::Document { id, .. }) if *id == document);
    if showing && app.work.side.open {
        load_proposals(app, &document);
        if receipt.proposal_id().is_none() {
            reload_preview(app, &document);
        }
        return;
    }
    let title = title_of(app, &document);
    open(
        app,
        WorkSubject::Document {
            id: document,
            title,
        },
    );
}

// Why: the reducer's hook for every store change; only the open session's
// reach the pane.
pub fn on_change(app: &mut LiveApp, change: &Change) {
    if change.session_id() != app.current() {
        return;
    }
    match change {
        Change::ArtifactUpdated(artifact) => artifact_changed(app, artifact),
        Change::ArtifactRemoved { artifact_id, .. } => app.work.forget(artifact_id.as_str()),
        Change::PartUpdated(part) => edit_receipt(app, part),
        _ => {},
    }
    follow(app);
}

// Why: a card in flight or in conflict keeps its state across a read, an
// Accept all keeps only the proposals still listed, and a card no longer
// open was settled in the browser ([`settle`]).
fn proposals_read(
    app: &mut LiveApp,
    document: String,
    result: Result<Vec<DriveProposalDetail>, DriveProblem>,
) {
    let held = app.work.proposals.entry(document.clone()).or_default();
    let (details, closed): (Vec<_>, Vec<_>) = match result {
        Ok(details) => details.into_iter().partition(|d| d.proposal.status == OPEN),
        Err(problem) => {
            held.load = ProposalsLoad::Failed(problem);
            return;
        },
    };
    let before: Vec<String> = held.cards.iter().map(|c| c.id.clone()).collect();
    let now = Utc::now();
    let kept: HashMap<String, ProposalState> = held
        .cards
        .drain(..)
        .filter(|c| c.state.busy() || matches!(c.state, ProposalState::Conflict { .. }))
        .map(|c| (c.id, c.state))
        .collect();
    held.cards = details
        .iter()
        .map(|detail| {
            let mut card = convert::detailed_card(detail, now);
            if let Some(state) = kept.get(&card.id) {
                card.state = state.clone();
            }
            card
        })
        .collect();
    let listed: Vec<String> = held.cards.iter().map(|c| c.id.clone()).collect();
    held.queue.retain(|id| listed.contains(id));
    held.load = ProposalsLoad::Ready;
    let gone: Vec<String> = before.into_iter().filter(|id| !listed.contains(id)).collect();
    settle(app, &document, &gone, &closed);
}

// Why: the person accepts an edit in the browser, so the shown document's
// proposals are read again when the window comes back to the front.
pub fn refresh_proposals(app: &mut LiveApp) {
    let shown = match app.work.pane.current() {
        Some(WorkSubject::Document { id, .. }) if app.work.side.open => id.clone(),
        _ => return,
    };
    load_proposals(app, &shown);
}

fn resolved(
    app: &mut LiveApp,
    document: &str,
    proposal: &str,
    accept: bool,
    result: Result<(), ResolveProblem>,
) {
    let Some(held) = app.work.proposals.get_mut(document) else {
        return;
    };
    let next = match result {
        Ok(()) => {
            held.cards.retain(|c| c.id != proposal);
            true
        },
        Err(problem) => {
            let state = match problem {
                ResolveProblem::Conflict(reason) => ProposalState::Conflict { reason },
                ResolveProblem::Failed(problem) => ProposalState::Failed {
                    reason: words(problem).to_owned(),
                },
            };
            if let Some(card) = held.cards.iter_mut().find(|c| c.id == proposal) {
                card.state = state;
            }
            held.queue.clear();
            false
        },
    };
    if next && accept {
        reload_preview(app, document);
    }
    if next {
        accept_next(app, document);
    }
}

fn live(app: &mut LiveApp, event: &DocumentLiveEvent) {
    let Some(document) = event.document_id().map(ToString::to_string) else {
        return;
    };
    if app.work.watching.as_deref() != Some(document.as_str()) {
        return;
    }
    if matches!(
        event,
        DocumentLiveEvent::RevisionCreated { .. } | DocumentLiveEvent::ProposalAccepted { .. }
    ) {
        reload_preview(app, &document);
    }
    load_proposals(app, &document);
}

pub fn work_event(app: &mut LiveApp, event: WorkEvent) {
    match event {
        WorkEvent::Proposals { document, result } => proposals_read(app, document, result),
        WorkEvent::ProposalResolved {
            document,
            proposal,
            accept,
            result,
        } => {
            resolved(app, &document, &proposal, accept, result);
        },
        WorkEvent::DocumentLive(event) => live(app, &event),
        WorkEvent::Artifacts { session, result } => {
            if app.current() == Some(&session) {
                match result {
                    Ok(artifacts) => {
                        for artifact in &artifacts {
                            app.work.hold(convert::artifact_view(artifact));
                        }
                    },
                    Err(cause) => {
                        tracing::warn!(%cause, "the session's artifacts could not be read")
                    },
                }
            }
        },
        WorkEvent::ArtifactChanged(artifact) => on_change(app, &Change::ArtifactUpdated(artifact)),
        WorkEvent::ArtifactRemoved { session, artifact } => {
            if app.current() == Some(&session) {
                app.work.forget(&artifact);
            }
        },
        WorkEvent::FormSent { artifact, result } => {
            if let Some(drafted) = app.work.drafts.get_mut(&artifact) {
                drafted.draft.set_submitting(false);
            }
            if let Err(cause) = result {
                app.toast_failure(strings::FORM_FAILED, cause, None);
            }
        },
    }
    follow(app);
}
