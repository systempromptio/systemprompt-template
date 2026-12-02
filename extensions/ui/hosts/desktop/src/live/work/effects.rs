//! What the working pane asks the services to do ([`WorkEffect`]) and what
//! comes back ([`WorkEvent`]), carried out the way `runner` carries out every
//! effect:
//!
//! each read on the runtime, its answer posted to the window as an [`Event`].
//!
//! The binding is the work extension's, set at once; the open document's live
//! channel is one task, replaced when the pane shows another document and
//! aborted when it shows none.

use std::path::PathBuf;
use std::sync::Mutex;

use systemprompt_drive::client::DriveClient;
use systemprompt_drive::error::DriveError;
use systemprompt_engine::store::{Artifact, SessionId};
use systemprompt_harness::client::screen::drive::DriveFailure;
use systemprompt_harness::client::session::bind_work;
use systemprompt_harness::members::drive::{DriveHandle, DriveWithheld};
use systemprompt_identifiers::{DocumentId, DocumentProposalId};
use systemprompt_models::documents::client::{DocumentLiveEvent, DriveProposalDetail};
use systemprompt_models::work::WorkContext;
use tokio::task::JoinHandle;

use super::super::Event;
use super::super::composer::deliver;
use super::super::destinations::drive::DriveProblem;
use super::super::effect::Outgoing;
use super::super::runner::ServiceLink;

// Why: the status the Drive gives a proposal that still waits on a person.
const OPEN: &str = "open";
const INVALID: DriveProblem = DriveProblem::Failed(DriveFailure::Invalid);

/// What the working pane asks the services to do. Documents and proposals
/// are named by the ids the views hold, parsed when the effect runs.
#[derive(Debug, Clone)]
pub enum WorkEffect {
    // Why: `None` unbinds the session.
    BindWork {
        session: SessionId,
        context: Option<WorkContext>,
    },
    WatchDocument(String),
    Unwatch,
    LoadProposals(String),
    ResolveProposal {
        document: String,
        proposal: String,
        accept: bool,
        note: Option<String>,
    },
    LoadArtifacts(SessionId),
    // Why: a submitted form goes to the session as a message of its own,
    // never through the composer, whose draft it must not clear.
    SubmitForm {
        artifact: String,
        session: SessionId,
        directory: PathBuf,
        outgoing: Outgoing,
    },
}

/// Why a decision on a proposal did not land: the document moved on under
/// it (with the instance's words), or the Drive's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveProblem {
    Conflict(String),
    Failed(DriveProblem),
}

#[derive(Debug, Clone)]
pub enum WorkEvent {
    // Why: the open proposals, oldest first, each with the blocks it touches.
    Proposals {
        document: String,
        result: Result<Vec<DriveProposalDetail>, DriveProblem>,
    },
    ProposalResolved {
        document: String,
        proposal: String,
        accept: bool,
        result: Result<(), ResolveProblem>,
    },
    DocumentLive(DocumentLiveEvent),
    Artifacts {
        session: SessionId,
        result: Result<Vec<Artifact>, String>,
    },
    ArtifactChanged(Artifact),
    ArtifactRemoved {
        session: SessionId,
        artifact: String,
    },
    FormSent {
        artifact: String,
        result: Result<(), String>,
    },
}

static WATCH: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

// Why: one live channel at a time: the one it replaces is aborted, which
// drops the channel and stops its task.
fn swap_watch(next: Option<JoinHandle<()>>) {
    match WATCH.lock() {
        Ok(mut held) => {
            if let Some(old) = std::mem::replace(&mut *held, next) {
                old.abort();
            }
        },
        Err(_) => {
            if let Some(next) = next {
                next.abort();
            }
        },
    }
}

fn client(handle: &DriveHandle) -> Result<DriveClient, DriveProblem> {
    handle
        .client()
        .map_err(|DriveWithheld| DriveProblem::Withheld)
}

fn problem(error: &DriveError) -> DriveProblem {
    DriveProblem::Failed(DriveFailure::from(error))
}

#[expect(
    clippy::map_err_ignore,
    reason = "OnceLock::set hands back the rejected value, not a cause"
)]
fn document_id(document: &str) -> Result<DocumentId, DriveProblem> {
    DocumentId::try_new(document.to_owned()).map_err(|_| INVALID)
}

async fn proposals(
    handle: &DriveHandle,
    document: &str,
) -> Result<Vec<DriveProposalDetail>, DriveProblem> {
    let id = document_id(document)?;
    let drive = client(handle)?;
    let listed = drive.proposals(&id).await.map_err(|e| problem(&e))?;
    let mut details = Vec::new();
    for proposal in listed.into_iter().filter(|p| p.status == OPEN) {
        let detail = match drive.proposal(&id, &proposal.id).await {
            Ok(detail) => detail,
            Err(error) => {
                tracing::debug!(%error, "a proposal's blocks could not be read; its card shows none");
                DriveProposalDetail {
                    proposal,
                    lines: Vec::new(),
                    changes: Vec::new(),
                }
            },
        };
        details.push(detail);
    }
    details.sort_by(|a, b| a.proposal.created_at.cmp(&b.proposal.created_at));
    Ok(details)
}

#[expect(
    clippy::map_err_ignore,
    reason = "OnceLock::set hands back the rejected value, not a cause"
)]
async fn resolve(
    handle: &DriveHandle,
    document: &str,
    proposal: &str,
    accept: bool,
    note: Option<&str>,
) -> Result<(), ResolveProblem> {
    let id = document_id(document).map_err(ResolveProblem::Failed)?;
    let proposal = DocumentProposalId::try_new(proposal.to_owned())
        .map_err(|_| ResolveProblem::Failed(INVALID))?;
    let drive = client(handle).map_err(ResolveProblem::Failed)?;
    let answer = if accept {
        drive.accept_proposal(&id, &proposal).await
    } else {
        drive.reject_proposal(&id, &proposal, note).await
    };
    answer.map(drop).map_err(|error| match &error {
        DriveError::Conflict { .. } => ResolveProblem::Conflict(error.to_string()),
        _ => ResolveProblem::Failed(problem(&error)),
    })
}

async fn watch(link: &'static ServiceLink, drive: DriveClient, id: DocumentId) {
    let mut live = match drive.live(&id) {
        Ok(live) => live,
        Err(error) => {
            tracing::debug!(%error, "the document's live channel did not open");
            return;
        },
    };
    while let Some(event) = live.next().await {
        link.post(Event::Work(WorkEvent::DocumentLive(event)));
    }
}

fn spawn(link: &'static ServiceLink, job: impl Future<Output = WorkEvent> + Send + 'static) {
    link.runtime
        .spawn(async move { link.post(Event::Work(job.await)) });
}

pub fn run(link: &'static ServiceLink, effect: WorkEffect) {
    let s = &link.services;
    match effect {
        WorkEffect::BindWork { session, context } => bind_work(&s.work, &session, context),
        WorkEffect::WatchDocument(document) => {
            let started = document_id(&document)
                .and_then(|id| client(&s.drive).map(|drive| (drive, id)))
                .map(|(drive, id)| link.runtime.spawn(watch(link, drive, id)));
            swap_watch(started.ok());
        },
        WorkEffect::Unwatch => swap_watch(None),
        WorkEffect::LoadProposals(document) => spawn(link, async move {
            let result = proposals(&s.drive, &document).await;
            WorkEvent::Proposals { document, result }
        }),
        WorkEffect::ResolveProposal {
            document,
            proposal,
            accept,
            note,
        } => spawn(link, async move {
            let result = resolve(&s.drive, &document, &proposal, accept, note.as_deref()).await;
            WorkEvent::ProposalResolved {
                document,
                proposal,
                accept,
                result,
            }
        }),
        WorkEffect::LoadArtifacts(session) => spawn(link, async move {
            let result = s.store.artifacts(&session).map_err(|e| e.to_string());
            WorkEvent::Artifacts { session, result }
        }),
        WorkEffect::SubmitForm {
            artifact,
            session,
            directory,
            outgoing,
        } => spawn(link, async move {
            let result = deliver(s, session, directory, outgoing).await;
            WorkEvent::FormSent { artifact, result }
        }),
    }
}
