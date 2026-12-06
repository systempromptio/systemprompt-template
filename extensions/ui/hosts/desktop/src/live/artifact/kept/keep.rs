//! Keep as one job: a Keep in a chat with no instance context makes one with
//! the bridge session (a context that cannot be made fails the Keep in words,
//! since the live-page routes and the chat's listing need it); a first Keep
//! finds or makes the Artifacts folders and imports the page; a later one
//! rewrites the document as the person over the revision last written, and
//! when another write landed first writes once more over the head the refusal
//! names. A person's Keep of an artifact with a binding or actions declares
//! its manifest in the same step.

use systemprompt_artifact_wire::{self as wire, KeptArtifact, Provenance};
use systemprompt_models::documents::live_pages::Capabilities;
use systemprompt_ui_sections::row::RowRef;

use super::broker::{PutFault, Refusal};
use super::place::{self, KeepPlace};
use super::record::KeptRecord;
use super::seam::{KeptSeam, On};

const NAME_SUFFIX: &str = ".html";

#[derive(Debug, Clone)]
pub(crate) struct KeepJob {
    pub row: RowRef,
    pub session: String,
    pub title: String,
    pub version: u32,
    pub body: wire::Body,
    pub place: KeepPlace,
    pub existing: Option<KeptRecord>,
    // Why: the copy kept before, whose binding and actions carry over.
    pub island: Option<KeptArtifact>,
    // Why: a session artifact's id; a document row names none.
    pub artifact: Option<String>,
    pub write_version: Option<u32>,
}

#[derive(Debug, Clone)]
pub(crate) struct Landed {
    pub document: String,
    pub revision: String,
    pub folder: Option<String>,
    pub context: Option<String>,
    pub island: KeptArtifact,
    pub declared: bool,
}

fn island(job: &KeepJob) -> KeptArtifact {
    let mut kept = job
        .island
        .clone()
        .unwrap_or_else(|| KeptArtifact::new(job.title.clone(), job.body.clone()));
    kept.title.clone_from(&job.title);
    kept.body = job.body.clone();
    kept.undeclared = false;
    if let Some(artifact) = &job.artifact {
        kept.provenance = Some(Provenance {
            session_id: job.session.clone(),
            artifact_id: artifact.clone(),
            version: job.version,
        });
    }
    kept
}

async fn rewrite(
    seam: &dyn KeptSeam,
    document: &str,
    base: Option<String>,
    html: &str,
    context: Option<String>,
) -> Result<String, Refusal> {
    let base = match base {
        Some(base) => base,
        None => head(seam, document).await?,
    };
    let first = seam
        .put_content(document.to_owned(), base, html.to_owned(), context.clone())
        .await;
    match first {
        Ok(revision) => Ok(revision),
        Err(PutFault::Stale(head_given)) => {
            let base = match head_given {
                Some(h) => h,
                None => head(seam, document).await?,
            };
            seam.put_content(document.to_owned(), base, html.to_owned(), context)
                .await
                .map_err(|fault| match fault {
                    PutFault::Refused(refusal) => refusal,
                    PutFault::Stale(_) => Refusal::Failed,
                })
        },
        Err(PutFault::Refused(refusal)) => Err(refusal),
    }
}

pub(crate) async fn owned_context(
    seam: &dyn KeptSeam,
    held: Option<String>,
    name: &str,
) -> Result<String, Refusal> {
    if let Some(context) = held {
        return Ok(context);
    }
    seam.create_context(name.to_owned())
        .await
        .map_err(|refusal| match refusal {
            Refusal::Code(_) | Refusal::Offline => refusal,
            _ => Refusal::NoContext,
        })
}

async fn head(seam: &dyn KeptSeam, document: &str) -> Result<String, Refusal> {
    seam.read_html(document.to_owned())
        .await?
        .1
        .ok_or(Refusal::Failed)
}

async fn create(
    seam: &dyn KeptSeam,
    job: &KeepJob,
    html: String,
    context: &str,
) -> Result<(String, String, String), Refusal> {
    let folder = place::folder(seam, &job.place).await?;
    let name = format!("{}{NAME_SUFFIX}", place::clean(&job.title));
    let (document, revision) = seam
        .import_html(name, html, folder.clone(), Some(context.to_owned()))
        .await?;
    Ok((document, revision, folder))
}

pub(crate) async fn keep(seam: &dyn KeptSeam, job: KeepJob) -> Result<Landed, Refusal> {
    let kept = island(&job);
    wire::validate(&kept).map_err(|_invalid| {
        Refusal::Code(systemprompt_models::documents::live_pages::LivePageCode::InvalidContent)
    })?;
    let html = wire::page(&kept).map_err(|_unwritable| Refusal::Failed)?;
    let context = owned_context(seam, job.place.context.clone(), &job.place.conversation).await?;
    let (document, revision, folder) = if let Some(record) = &job.existing {
        let revision = rewrite(
            seam,
            &record.document,
            record.revision.clone(),
            &html,
            Some(context.clone()),
        )
        .await?;
        (record.document.clone(), revision, None)
    } else {
        let (d, r, f) = create(seam, &job, html, &context).await?;
        (d, r, Some(f))
    };
    let on = On {
        document: document.clone(),
        context: Some(context.clone()),
    };
    let declared = declare_kept(seam, on, &kept).await;
    Ok(Landed {
        document,
        revision,
        folder,
        context: Some(context),
        island: kept,
        declared,
    })
}

// Why: the person pressed Keep, so declaring is their act; a page with no
// binding and no actions declares nothing.
async fn declare_kept(seam: &dyn KeptSeam, on: On, kept: &KeptArtifact) -> bool {
    if kept.binding.is_none() && kept.actions.is_empty() {
        return false;
    }
    let Ok(capabilities) = serde_json::from_value::<Capabilities>(wire::manifest(kept)) else {
        return false;
    };
    seam.declare(on, capabilities)
        .await
        .is_ok_and(|view| view.declared)
}
