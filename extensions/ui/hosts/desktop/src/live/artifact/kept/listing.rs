//! The chat's kept list as one job: every document the record, the agent's
//! tool results and the chat's context name, read once; a document whose
//! content holds no artifact island is not an artifact and is skipped. A
//! document with a binding or actions has its manifest and the viewer's
//! permissions read beside it.

use std::collections::BTreeSet;

use systemprompt_artifact_wire::{KeptArtifact, decode_html};
use systemprompt_models::documents::live_pages::{LivePageManifestView, LivePagePermissions};

use super::seam::{KeptSeam, On};

#[derive(Debug, Clone)]
pub(crate) struct ListJob {
    pub session: String,
    pub documents: Vec<String>,
    pub context: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct Found {
    pub document: String,
    pub revision: Option<String>,
    pub island: KeptArtifact,
    pub view: Option<LivePageManifestView>,
    pub permissions: Option<LivePagePermissions>,
}

async fn one(seam: &dyn KeptSeam, document: String, context: Option<&String>) -> Option<Found> {
    let (html, revision) = seam.read_html(document.clone()).await.ok()?;
    let island = decode_html(&html).ok()?;
    let live = island.binding.is_some() || !island.actions.is_empty();
    let on = On {
        document: document.clone(),
        context: context.cloned(),
    };
    let (view, permissions) = if live {
        (
            seam.manifest(on.clone()).await.ok(),
            seam.permissions(on).await.ok(),
        )
    } else {
        (None, None)
    };
    Some(Found {
        document,
        revision,
        island,
        view,
        permissions,
    })
}

pub(crate) async fn list(seam: &dyn KeptSeam, job: ListJob) -> Vec<Found> {
    let mut seen = BTreeSet::new();
    let mut documents = job.documents;
    if let Some(context) = job.context.clone() {
        // Why: discard-ok: an unreadable context listing leaves the record's
        // documents, which are still read.
        if let Ok(more) = seam.list_context(context).await {
            documents.extend(more);
        }
    }
    let mut found = Vec::new();
    for document in documents {
        if !seen.insert(document.clone()) {
            continue;
        }
        if let Some(item) = one(seam, document, job.context.as_ref()).await {
            found.push(item);
        }
    }
    found
}
