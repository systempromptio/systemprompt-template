//! Moving to the trash: one entry or the selection, confirmed once and
//! drawn gone at once; a document put back by Undo or from the trash.

use super::super::intent::DriveIntent;
use super::super::model::Target;
use super::super::port::{DrivePort, DriveRequest};
use super::super::state::{DrivePage, DrivePending, DriveSheet, TrashAsk, Trashed};
use super::edits::{selected_targets, send};
use crate::row::RowRef;

fn remove<P: DrivePort>(port: &mut P, target: Target) {
    let pending = (target.id().clone(), DrivePending::Removed);
    send(port, Some(pending), |ticket| DriveRequest::Trash {
        ticket,
        target,
    });
}

// Why: what was confirmed goes to the trash, drawn gone at once. Documents
// can be put back, so they are remembered for Undo; a folder is deleted.
fn confirm_trash<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let DriveSheet::Trash(ask) = std::mem::take(&mut s.sheet) else {
        return;
    };
    let targets = match ask {
        TrashAsk::One(target) => vec![target],
        TrashAsk::Selected => selected_targets(s),
    };
    s.selected = None;
    let documents: Vec<RowRef> = targets
        .iter()
        .filter_map(|target| match target {
            Target::Document(id) => Some(id.clone()),
            Target::Folder(_) => None,
        })
        .collect();
    let name = documents
        .first()
        .and_then(|id| s.entry(id))
        .map(|entry| entry.name.clone());
    s.trashed = name.map(|name| Trashed {
        ids: documents,
        name,
    });
    if let DrivePage::Document(open) = &s.page
        && targets.iter().any(|target| target.id() == open)
    {
        s.page = DrivePage::List;
        s.reader = None;
    }
    for target in targets {
        remove(port, target);
    }
}

pub(super) fn trash<P: DrivePort>(port: &mut P, intent: DriveIntent) {
    let s = port.drive();
    match intent {
        DriveIntent::AskTrash(id) => {
            if let Some(entry) = s.entry(&id) {
                s.sheet = DriveSheet::Trash(TrashAsk::One(entry.target()));
            }
        },
        DriveIntent::AskTrashSelected => {
            if s.selected.as_ref().is_some_and(|ids| !ids.is_empty()) {
                s.sheet = DriveSheet::Trash(TrashAsk::Selected);
            }
        },
        DriveIntent::UndoTrash => {
            let ids = s.trashed.take().map_or_else(Vec::new, |t| t.ids);
            for id in ids {
                send(port, None, |ticket| DriveRequest::Restore { ticket, id });
            }
        },
        _ => confirm_trash(port),
    }
}

pub(super) fn restore<P: DrivePort>(port: &mut P, id: RowRef) {
    let s = port.drive();
    if let Some(trashed) = &mut s.trashed {
        trashed.ids.retain(|held| held != &id);
        if trashed.ids.is_empty() {
            s.trashed = None;
        }
    }
    send(port, None, |ticket| DriveRequest::Restore { ticket, id });
}
