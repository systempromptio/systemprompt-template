//! How the working pane takes in what the services and the store report:
//!
//! the open session's artifacts as they are written and removed (a new one from
//! the running turn opens in the pane), a document edit's receipt (its
//! proposals read again and the document shown), the proposals read, a
//! decision's answer, and the open document's live channel.
//!
//! Every Drive tool that names a document leaves a receipt: the document opens
//! in the pane and the Drive's list is read again.

use std::collections::HashMap;

use chrono::Utc;
use systemprompt_device_members::work::model::DocumentEditReceipt;
use systemprompt_engine::store::Change;
use systemprompt_identifiers::{DocumentId, DocumentProposalId};
use systemprompt_models::documents::client::{DocumentLiveEvent, DriveProposalDetail};
use systemprompt_models::session::{Artifact, Part, PartBody, ToolState};
use systemprompt_ui_views::drive::ProposalState;
use systemprompt_ui_views::frame::work::WorkSubject;

use super::super::destinations::drive::{DriveEffect, DriveProblem, read as read_drive};
use super::super::edits::proposals::{OPEN, settle};
use super::super::toasts::words::HostWords;
use super::super::{Effect, LiveApp, OpenSession};
use super::intents::{load_proposals, open};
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
        .filter(|o| o.id == document)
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
            .find(|i| i.id == document)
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
    super::super::artifact::mirror_hold(app, artifact);
    if fresh && running {
        open(app, subject);
    }
}

// JSON: a completed tool's metadata is the store's map; the receipt is the
// typed struct the Drive tool wrote into it.
fn receipt_of(part: &Part) -> Option<(String, DocumentEditReceipt, Option<String>)> {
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
    let ToolState::Completed {
        metadata, input, ..
    } = state.as_ref()
    else {
        return None;
    };
    let receipt = serde_json::from_value(serde_json::Value::Object(metadata.clone())).ok()?;
    // JSON: drive_create names the document it makes in its input's "name".
    let named = input
        .get("name")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    Some((call_id.to_string(), receipt, named))
}

fn edit_receipt(app: &mut LiveApp, part: &Part) {
    let Some((call, receipt, named)) = receipt_of(part) else {
        return;
    };
    if !app.work.receipts.insert(call) {
        return;
    }
    read_drive(app);
    let document = receipt.document_id().to_string();
    if super::centre::in_view(app).as_deref() == Some(document.as_str()) {
        load_proposals(app, &document);
        if receipt.proposal_id().is_none() {
            reload_preview(app, &document);
        }
        return;
    }
    // Why: a document the turn just made is not listed yet; the tool's own
    // input names it, so the pane titles it at once.
    let title = named.unwrap_or_else(|| title_of(app, &document));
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
        Change::ArtifactRemoved { artifact_id, .. } => {
            app.work.forget(artifact_id.as_str());
            super::super::artifact::mirror_forget(app, artifact_id.as_str());
        },
        Change::PartUpdated(part) => edit_receipt(app, part),
        _ => {},
    }
    follow(app);
}

// Why: a card in flight or in conflict keeps its state across a read, an
// Accept all keeps only the proposals still listed, and a card that is not
// open was settled in the browser ([`settle`]).
fn proposals_read(
    app: &mut LiveApp,
    document: &str,
    result: Result<Vec<DriveProposalDetail>, DriveProblem>,
) {
    let held = app.work.proposals.entry(document.to_owned()).or_default();
    let (details, closed): (Vec<_>, Vec<_>) = match result {
        Ok(details) => details.into_iter().partition(|d| d.proposal.status == OPEN),
        Err(problem) => {
            held.load = ProposalsLoad::Failed(problem);
            return;
        },
    };
    let before: Vec<DocumentProposalId> = held.cards.iter().map(|c| c.id.clone()).collect();
    let now = Utc::now();
    let kept: HashMap<DocumentProposalId, ProposalState> = held
        .cards
        .drain(..)
        .filter(|c| {
            c.state.busy()
                || matches!(
                    c.state,
                    ProposalState::Conflict { .. } | ProposalState::Refused
                )
        })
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
    let listed: Vec<DocumentProposalId> = held.cards.iter().map(|c| c.id.clone()).collect();
    held.load = ProposalsLoad::Ready;
    let gone: Vec<DocumentProposalId> = before
        .iter()
        .filter(|id| !listed.contains(id))
        .cloned()
        .collect();
    settle(app, document, &gone, &closed);
}

// Why: the person accepts an edit in the browser, so the shown document's
// proposals are read again when the window comes back to the front.
pub fn refresh_proposals(app: &mut LiveApp) {
    if let Some(shown) = super::centre::in_view(app) {
        load_proposals(app, &shown);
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
    super::super::drive::ui::hinted(app);
}

pub fn work_event(app: &mut LiveApp, event: WorkEvent) {
    match event {
        WorkEvent::Proposals { document, result } => proposals_read(app, &document, result),
        WorkEvent::DocumentLive(event) => live(app, &event),
        WorkEvent::Reviewed {
            document,
            proposal,
            verdict,
            result,
        } => super::review::reviewed(app, (&document, &proposal), verdict, result),
        WorkEvent::Artifacts { session, result } => {
            if app.current() == Some(&session) {
                match result {
                    Ok(artifacts) => {
                        for artifact in &artifacts {
                            app.work.hold(convert::artifact_view(artifact));
                        }
                        super::super::artifact::mirror_held(app, &session, &artifacts);
                    },
                    Err(cause) => {
                        tracing::warn!(%cause, "the session's artifacts could not be read");
                    },
                }
            }
        },
        WorkEvent::ArtifactChanged(artifact) => on_change(app, &Change::ArtifactUpdated(artifact)),
        WorkEvent::ArtifactRemoved { session, artifact } => {
            if app.current() == Some(&session) {
                app.work.forget(&artifact);
                super::super::artifact::mirror_forget(app, &artifact);
            }
        },
        WorkEvent::PersonHeld(held) => super::review::person_held(app, held),
        WorkEvent::ArtifactWritten { artifact, result } => {
            super::super::artifact::write::written(app, &artifact, result);
        },
        WorkEvent::Told { artifact, result } => {
            super::super::artifact::tell::told(app, &artifact, result.is_ok());
        },
        WorkEvent::FormSent { artifact, result } => {
            if let Some(drafted) = app.work.drafts.get_mut(&artifact) {
                drafted.draft.set_submitting(false);
            }
            super::super::artifact::mirror_sent(app, &artifact, result.is_ok());
            if let Err(cause) = result {
                app.toast_failure(HostWords::FormFailed, cause.to_string(), None);
            }
        },
    }
    follow(app);
}
