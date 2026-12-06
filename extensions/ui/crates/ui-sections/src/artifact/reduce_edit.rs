//! How a person's edit of an artifact moves the section: drawn at once,
//! written as one new version at a time, queued while a write is in flight,
//! put back if the write is refused, and told to the agent once it lands.

use super::edit::{EditFault, EditOp, apply};
use super::intent::ArtifactIntent;
use super::port::{ArtifactAnswer, ArtifactAsked, ArtifactRequest};
use super::problem::ArtifactProblem;
use super::state::{Artifact, ArtifactState, Writing};
use crate::row::RowRef;

pub(super) fn step(state: &mut ArtifactState, intent: ArtifactIntent) -> Option<ArtifactRequest> {
    match intent {
        ArtifactIntent::BeginEdit { id, target } => {
            let edit = &mut state.items.get_mut(&id)?.look.edit;
            edit.open = Some(target);
            None
        },
        ArtifactIntent::CancelEdit(id) => {
            state.items.get_mut(&id)?.look.edit.open = None;
            None
        },
        ArtifactIntent::Edit { id, op } => edit(state.items.get_mut(&id)?, id, &op),
        ArtifactIntent::OpenVersions(id) => {
            state.items.get_mut(&id)?.look.versions_open = true;
            None
        },
        ArtifactIntent::CloseVersions(id) => {
            state.items.get_mut(&id)?.look.versions_open = false;
            None
        },
        ArtifactIntent::PreviewVersion { id, version } => {
            let look = &mut state.items.get_mut(&id)?.look;
            look.preview = version.filter(|v| look.shelf.get(*v).is_some());
            None
        },
        ArtifactIntent::DismissEditProblem(id) => {
            let edit = &mut state.items.get_mut(&id)?.look.edit;
            edit.refused = None;
            edit.stale_at = None;
            None
        },
        _ => None,
    }
}

fn edit(art: &mut Artifact, id: RowRef, op: &EditOp) -> Option<ArtifactRequest> {
    let shown = art.body.as_ref()?;
    let look = &mut art.look;
    let (next, note) = match apply(shown, op, &look.shelf) {
        Ok(done) => done,
        Err(EditFault::Unchanged) => {
            look.edit.open = None;
            return None;
        },
        Err(_) => {
            look.edit.refused = Some(ArtifactProblem::Invalid);
            return None;
        },
    };
    let title = match op {
        EditOp::Restore { version } => look.shelf.get(*version).map(|held| held.title.clone()),
        _ => None,
    };
    let before = shown.clone();
    look.edit.open = None;
    look.edit.refused = None;
    look.edit.stale_at = None;
    look.edit.saved = false;
    look.preview = None;
    art.body = Some(next.clone());
    if look.edit.writing.is_some() {
        if title.is_some() {
            look.edit.queued_title.clone_from(&title);
        }
        look.edit.queued.push(note);
        return None;
    }
    look.edit.writing = Some(Writing {
        base_version: art.version,
        before,
        sent: next.clone(),
        notes: vec![note],
        landed: Vec::new(),
        landed_version: None,
        title: title.clone(),
    });
    Some(ArtifactRequest::Write {
        id,
        base_version: art.version,
        title,
        body: next,
    })
}

pub(super) fn answer(state: &mut ArtifactState, answer: ArtifactAnswer) -> Option<ArtifactRequest> {
    match answer {
        ArtifactAnswer::Written { id, version } => written(state.items.get_mut(&id)?, id, version),
        ArtifactAnswer::WriteRefused {
            id,
            problem,
            current_version,
        } => put_back(state.items.get_mut(&id)?, id, problem, current_version),
        ArtifactAnswer::Told(id) => {
            state.items.get_mut(&id)?.look.edit.saved = false;
            None
        },
        _ => None,
    }
}

pub(super) fn refused(
    state: &mut ArtifactState,
    asked: ArtifactAsked,
    problem: ArtifactProblem,
) -> Option<ArtifactRequest> {
    match asked {
        ArtifactAsked::Write(id) => put_back(state.items.get_mut(&id)?, id, problem, None),
        ArtifactAsked::Tell(id) => {
            let edit = &mut state.items.get_mut(&id)?.look.edit;
            edit.refused = Some(ArtifactProblem::Untold);
            edit.saved = false;
            None
        },
        _ => None,
    }
}

fn written(art: &mut Artifact, id: RowRef, version: u32) -> Option<ArtifactRequest> {
    art.version = art.version.max(version);
    let writing = art.look.edit.writing.take()?;
    if let Some(title) = writing.title.clone() {
        art.title = title;
    }
    art.look
        .shelf
        .keep(version, art.title.clone(), writing.sent.clone());
    let mut landed = writing.landed;
    landed.extend(writing.notes);
    let edit = &mut art.look.edit;
    if edit.queued.is_empty() {
        edit.saved = true;
        return Some(ArtifactRequest::Tell {
            id,
            title: art.title.clone(),
            version,
            notes: landed,
        });
    }
    let shown = art.body.clone()?;
    let title = edit.queued_title.take();
    edit.writing = Some(Writing {
        base_version: version,
        before: writing.sent,
        sent: shown.clone(),
        notes: std::mem::take(&mut edit.queued),
        landed,
        landed_version: Some(version),
        title: title.clone(),
    });
    Some(ArtifactRequest::Write {
        id,
        base_version: version,
        title,
        body: shown,
    })
}

fn put_back(
    art: &mut Artifact,
    id: RowRef,
    problem: ArtifactProblem,
    current_version: Option<u32>,
) -> Option<ArtifactRequest> {
    let edit = &mut art.look.edit;
    edit.queued.clear();
    edit.queued_title = None;
    edit.refused = Some(problem);
    edit.stale_at = current_version;
    edit.saved = false;
    let writing = edit.writing.take()?;
    art.body = Some(writing.before);
    let version = writing.landed_version?;
    if writing.landed.is_empty() {
        return None;
    }
    Some(ArtifactRequest::Tell {
        id,
        title: art.title.clone(),
        version,
        notes: writing.landed,
    })
}
