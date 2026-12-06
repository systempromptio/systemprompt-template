//! An inline edit written to the session store as a new version: the request
//! carries the version the edit started from, a stale write is refused with
//! the store's current version (and the store read again), and a landed one is
//! held by the working pane as any later version is. `store_write` is the
//! blocking store call the effect runner makes.

use systemprompt_engine::store::{ArtifactEdit, Store, StoreError};
use systemprompt_identifiers::ArtifactId;
use systemprompt_models::session::{self as record, Artifact};
use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactBody, ArtifactProblem, ArtifactRequest, answer,
};
use systemprompt_ui_sections::row::RowRef;

use super::super::work::{WorkEffect, convert as work_convert};
use super::super::{Effect, LiveApp};
use super::back;
use super::port::{Port, mirror_hold};

pub(crate) use super::super::work::effects::WriteFault;

fn refused(app: &mut LiveApp, id: RowRef, problem: ArtifactProblem, current: Option<u32>) {
    answer(
        &mut Port(app),
        ArtifactAnswer::WriteRefused {
            id,
            problem,
            current_version: current,
        },
    );
}

pub(crate) fn write(
    app: &mut LiveApp,
    id: RowRef,
    base_version: u32,
    title: Option<String>,
    body: &ArtifactBody,
) {
    let Some(session) = app.current().cloned() else {
        refused(app, id, ArtifactProblem::Withheld, None);
        return;
    };
    let Some(stored) = back::body(body) else {
        refused(app, id, ArtifactProblem::Withheld, None);
        return;
    };
    app.push(Effect::Work(WorkEffect::WriteArtifact {
        session,
        id: id.0,
        base_version,
        title,
        body: stored,
    }));
}

pub(crate) fn written(app: &mut LiveApp, id: &str, result: Result<Artifact, WriteFault>) {
    let row = RowRef(id.to_owned());
    match result {
        Ok(artifact) => {
            app.work.hold(work_convert::artifact_view(&artifact));
            mirror_hold(app, &artifact);
            answer(
                &mut Port(app),
                ArtifactAnswer::Written {
                    id: row.clone(),
                    version: artifact.version,
                },
            );
            super::kept::after_written(app, &row);
        },
        Err(WriteFault::Stale { current }) => {
            refused(app, row, ArtifactProblem::Stale, Some(current));
            if let Some(session) = app.current().cloned() {
                app.push(Effect::Work(WorkEffect::LoadArtifacts(session)));
            }
        },
        Err(WriteFault::Other) => refused(app, row, ArtifactProblem::Unwritable, None),
    }
}

// Why: the port's request arm, kept here so the port names only the verbs.
pub(crate) fn request(app: &mut LiveApp, request: ArtifactRequest) {
    if matches!(&request, ArtifactRequest::Write { id, .. } if id.0.starts_with(super::kept::DOC_ROW))
    {
        return super::kept::write_doc(app, request);
    }
    if let ArtifactRequest::Write {
        id,
        base_version,
        title,
        body,
    } = request
    {
        write(app, id, base_version, title, &body);
    }
}

// Why: the stored artifact's message is passed so its transcript part moves
// to the new version in the same transaction.
pub(crate) fn store_write(
    store: &Store,
    id: &str,
    base_version: u32,
    title: Option<String>,
    body: record::ArtifactBody,
) -> Result<Artifact, WriteFault> {
    let id = ArtifactId::new(id);
    let message_id = match store.get_artifact(&id) {
        Ok(found) => found.and_then(|a| a.message_id),
        Err(error) => {
            tracing::warn!(%error, "the artifact could not be read before its write");
            return Err(WriteFault::Other);
        },
    };
    let edit = ArtifactEdit {
        base_version,
        title,
        body,
        message_id,
    };
    store
        .update_artifact(&id, edit)
        .map_err(|error| match error {
            StoreError::StaleArtifact {
                current_version, ..
            } => WriteFault::Stale {
                current: current_version,
            },
            other => {
                tracing::warn!(error = %other, "an inline edit could not be written");
                WriteFault::Other
            },
        })
}
