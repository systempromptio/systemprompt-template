//! Each change to the Drive: a name asked and checked, a folder or a
//! document made, a file brought in, an entry renamed, moved, copied or
//! trashed. A change that shows on a row is drawn at once under a ticket,
//! until the host's answer keeps it or puts it back.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::super::intent::DriveIntent;
use super::super::model::{DriveScope, Entry, Target};
use super::super::port::{DrivePort, DriveRequest};
use super::super::problem::{DriveNotice, DriveProblem, NoticeTitle};
use super::super::state::{
    DrivePage, DriveSheet, DriveState, MovePicker, NameAsk, NameForm, Optimism, Pending, Ticket,
    TrashAsk, Trashed,
};
use super::super::words::DriveSay;
use crate::row::RowRef;

// Why: one change on its way: a ticket for its answer, and the row drawn as
// it will be when the change shows on it.
fn send<P: DrivePort>(
    port: &mut P,
    pending: Option<(RowRef, Pending)>,
    request: impl FnOnce(Ticket) -> DriveRequest,
) {
    let s = port.drive();
    let ticket = s.ticket();
    if let Some((id, pending)) = pending {
        s.optimism.push(Optimism {
            ticket,
            id,
            pending,
            settled: false,
        });
    }
    port.request(request(ticket));
}

fn ask_name(s: &mut DriveState, ask: NameAsk, name: &str) {
    s.sheet = DriveSheet::Name(NameForm {
        ask,
        field: TextEdit::new(name),
        error: None,
    });
}

fn checked(typed: &str) -> Result<String, DriveProblem> {
    let name = typed.trim();
    if name.is_empty() {
        Err(DriveProblem::NameEmpty)
    } else if name.contains(['/', '\\']) {
        Err(DriveProblem::NameSeparator)
    } else {
        Ok(name.to_owned())
    }
}

fn submit<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let DriveSheet::Name(form) = &mut s.sheet else {
        return;
    };
    let name = match checked(&form.field.text) {
        Ok(name) => name,
        Err(problem) => {
            form.error = Some(problem);
            return;
        },
    };
    let ask = form.ask.clone();
    s.sheet = DriveSheet::None;
    let parent = s.folder().cloned();
    match ask {
        NameAsk::NewFolder => send(port, None, |ticket| DriveRequest::CreateFolder {
            ticket,
            name,
            parent,
        }),
        NameAsk::NewDocument => send(port, None, |ticket| DriveRequest::CreateDocument {
            ticket,
            name,
            parent,
        }),
        NameAsk::Rename(target) => {
            let unchanged = s.entry(target.id()).is_some_and(|e| e.name == name);
            if unchanged {
                return;
            }
            let pending = (target.id().clone(), Pending::Renamed(name.clone()));
            send(port, Some(pending), |ticket| DriveRequest::Rename {
                ticket,
                target,
                name,
            });
        },
    }
}

pub(super) fn name<P: DrivePort>(port: &mut P, intent: DriveIntent) {
    let s = port.drive();
    match intent {
        DriveIntent::AskNewFolder => ask_name(s, NameAsk::NewFolder, ""),
        DriveIntent::AskNewDocument => ask_name(s, NameAsk::NewDocument, ""),
        DriveIntent::AskRename(id) => {
            if let Some(entry) = s.entry(&id).cloned() {
                ask_name(s, NameAsk::Rename(entry.target()), &entry.name);
            }
        },
        _ => submit(port),
    }
}

pub(super) fn upload<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    s.sheet = DriveSheet::None;
    let parent = s.folder().cloned();
    port.request(DriveRequest::Upload { parent });
}

fn open_picker<P: DrivePort>(port: &mut P, moving: Vec<Target>, copy: bool) {
    if moving.is_empty() {
        return;
    }
    let s = port.drive();
    let trail = s.trail.clone();
    let at = trail.last().map(|crumb| crumb.id.clone());
    s.sheet = DriveSheet::Move(MovePicker {
        moving,
        copy,
        trail,
        folders: None,
        failed: None,
    });
    port.request(DriveRequest::Folders(at));
}

fn picker_read<P: DrivePort>(port: &mut P, step: impl FnOnce(&mut MovePicker)) {
    let DriveSheet::Move(picker) = &mut port.drive().sheet else {
        return;
    };
    step(picker);
    picker.folders = None;
    picker.failed = None;
    let at = picker.trail.last().map(|crumb| crumb.id.clone());
    port.request(DriveRequest::Folders(at));
}

// Why: the destination chosen. A folder is never put inside itself; a move
// out of the folder shown takes the row off the list at once.
fn confirm_picker<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let DriveSheet::Move(picker) = std::mem::take(&mut s.sheet) else {
        return;
    };
    let to = picker.trail.last().map(|crumb| crumb.id.clone());
    let inside = |target: &Target| matches!(target, Target::Folder(id) if picker.trail.iter().any(|c| &c.id == id));
    if picker.moving.iter().any(inside) {
        s.notice = Some(DriveNotice {
            title: NoticeTitle::NotChanged,
            problem: DriveProblem::IntoItself,
        });
        return;
    }
    s.selected = None;
    let leaves = s.scope == DriveScope::Mine && to.as_ref() != s.folder();
    for target in picker.moving {
        let to = to.clone();
        if picker.copy {
            let Some(name) = port.drive().entry(target.id()).map(|e| e.name.clone()) else {
                continue;
            };
            let name = DriveSay::CopyOf.say(port.drive().locale, &[("name", &name)]);
            let id = target.id().clone();
            send(port, None, |ticket| DriveRequest::Copy {
                ticket,
                id,
                name,
                to,
            });
        } else {
            let pending = leaves.then(|| (target.id().clone(), Pending::Removed));
            send(port, pending, |ticket| DriveRequest::Move {
                ticket,
                target,
                to,
            });
        }
    }
}

fn selected_targets(s: &DriveState) -> Vec<Target> {
    s.selected
        .iter()
        .flatten()
        .filter_map(|id| s.entry(id).map(Entry::target))
        .collect()
}

pub(super) fn picker<P: DrivePort>(port: &mut P, intent: DriveIntent) {
    let s = port.drive();
    match intent {
        DriveIntent::AskMove(id) => {
            let moving = s.entry(&id).map(Entry::target);
            open_picker(port, moving.into_iter().collect(), false);
        },
        // Why: only a document is copied; a folder has no copy call.
        DriveIntent::AskCopy(id) => {
            let moving = s.entry(&id).filter(|e| !e.is_folder()).map(Entry::target);
            open_picker(port, moving.into_iter().collect(), true);
        },
        DriveIntent::AskMoveSelected => {
            let moving = selected_targets(s);
            open_picker(port, moving, false);
        },
        DriveIntent::PickerOpen(id) => picker_read(port, |picker| {
            let found = picker.folders.iter().flatten().find(|c| c.id == id);
            if let Some(crumb) = found.cloned() {
                picker.trail.push(crumb);
            }
        }),
        DriveIntent::PickerUp => picker_read(port, |picker| {
            picker.trail.pop();
        }),
        _ => confirm_picker(port),
    }
}

fn remove<P: DrivePort>(port: &mut P, target: Target) {
    let pending = (target.id().clone(), Pending::Removed);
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
