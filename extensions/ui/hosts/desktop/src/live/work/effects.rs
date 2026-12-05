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

use systemprompt_device_members::drive::{DriveHandle, DriveWithheld};
use systemprompt_device_members::work::bind_work;
use systemprompt_device_members::work::model::WorkContext;
use systemprompt_drive::client::DriveClient;
use systemprompt_drive::error::DriveError;
use systemprompt_engine::store::SessionId;
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::client::{DocumentLiveEvent, DriveProposalDetail};
use systemprompt_models::session::{Artifact, ArtifactBody};
use systemprompt_ui_screens::build::drive::DriveFailure;
use tokio::task::JoinHandle;

use super::super::Event;
use super::super::composer::deliver;
use super::super::destinations::drive::DriveProblem;
use super::super::effect::Outgoing;
use super::super::error::LiveError;
use super::super::runner::ServiceLink;
use super::review::{ProposalVerdict, ReviewFailure, answer, name_all};

// Why: the status the Drive gives a proposal that still waits on a person.
const OPEN: &str = "open";
pub(super) const INVALID: DriveProblem = DriveProblem::Failed(DriveFailure::Invalid);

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
    // Why: the person answers a proposal on a document; ids as the views hold them.
    Review {
        document: String,
        proposal: String,
        verdict: ProposalVerdict,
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
    // Why: an inline edit as a new version from the version it started at.
    WriteArtifact {
        session: SessionId,
        id: String,
        base_version: u32,
        title: Option<String>,
        body: ArtifactBody,
    },
    // Why: the agent told of a landed edit, sent as the form's message is.
    TellAgent {
        artifact: String,
        session: SessionId,
        directory: PathBuf,
        outgoing: Outgoing,
    },
}

// Why: a stale write names the store's current version; any other failure
// is one the person cannot answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteFault {
    Stale { current: u32 },
    Other,
}

#[derive(Debug, Clone)]
pub enum WorkEvent {
    // Why: the open proposals, oldest first, each with the blocks it touches.
    Proposals {
        document: String,
        result: Result<Vec<DriveProposalDetail>, DriveProblem>,
    },
    DocumentLive(DocumentLiveEvent),
    Reviewed {
        document: String,
        proposal: String,
        verdict: ProposalVerdict,
        result: Result<(), ReviewFailure>,
    },
    Artifacts {
        session: SessionId,
        result: Result<Vec<Artifact>, LiveError>,
    },
    ArtifactChanged(Artifact),
    ArtifactRemoved {
        session: SessionId,
        artifact: String,
    },
    FormSent {
        artifact: String,
        result: Result<(), LiveError>,
    },
    // Why: whether the person's UI session is held, heard once per change.
    PersonHeld(bool),
    ArtifactWritten {
        artifact: String,
        result: Result<Artifact, WriteFault>,
    },
    Told {
        artifact: String,
        result: Result<(), LiveError>,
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

pub(super) fn problem(error: &DriveError) -> DriveProblem {
    DriveProblem::Failed(DriveFailure::from(error))
}

pub(super) fn document_id(document: &str) -> Result<DocumentId, DriveProblem> {
    DocumentId::try_new(document.to_owned()).map_err(|_invalid| INVALID)
}

async fn proposals(
    handle: &DriveHandle,
    document: &str,
) -> Result<Vec<DriveProposalDetail>, DriveProblem> {
    let id = document_id(document)?;
    let drive = client(handle)?;
    let listed = drive.proposals(&id).await.map_err(|e| problem(&e))?;
    let mut details = Vec::new();
    // Why: a proposal settled in the browser stays listed with how it ended;
    // only an open one needs its blocks read.
    for proposal in listed {
        if proposal.status != OPEN {
            details.push(DriveProposalDetail {
                proposal,
                lines: Vec::new(),
                changes: Vec::new(),
            });
            continue;
        }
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
    name_all(&drive, &id, &mut details).await;
    Ok(details)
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
        WorkEffect::Review {
            document,
            proposal,
            verdict,
        } => spawn(link, async move {
            let result = answer((&s.drive, &s.person), (&document, &proposal), verdict).await;
            WorkEvent::Reviewed {
                document,
                proposal,
                verdict,
                result,
            }
        }),
        // Why: the store reads its file in place; that waits on a blocking
        // thread, not a runtime worker.
        WorkEffect::LoadArtifacts(session) => {
            link.runtime.spawn_blocking(move || {
                let result = s.store.artifacts(&session).map_err(LiveError::from);
                link.post(Event::Work(WorkEvent::Artifacts { session, result }));
            });
        },
        WorkEffect::SubmitForm {
            artifact,
            session,
            directory,
            outgoing,
        } => spawn(link, async move {
            let result = deliver(s, session, directory, outgoing).await;
            WorkEvent::FormSent { artifact, result }
        }),
        WorkEffect::WriteArtifact {
            session: _,
            id,
            base_version,
            title,
            body,
        } => {
            link.runtime.spawn_blocking(move || {
                let result = super::super::artifact::write::store_write(
                    &s.store,
                    &id,
                    base_version,
                    title,
                    body,
                );
                link.post(Event::Work(WorkEvent::ArtifactWritten {
                    artifact: id,
                    result,
                }));
            });
        },
        WorkEffect::TellAgent {
            artifact,
            session,
            directory,
            outgoing,
        } => spawn(link, async move {
            let result = deliver(s, session, directory, outgoing).await;
            WorkEvent::Told { artifact, result }
        }),
    }
}
