//! Each change to the Drive: a name asked and checked, a folder or a
//! document made, an entry renamed, moved or copied. A change that shows on a
//! row is drawn at once under a ticket, until the host's answer keeps it or
//! puts it back.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::super::intent::DriveIntent;
use super::super::model::{DriveScope, Entry, Target};
use super::super::port::{DrivePort, DriveRequest};
use super::super::problem::{DriveNotice, DriveNoticeTitle, DriveProblem};
use super::super::state::{
    DrivePending, DriveSheet, DriveState, MovePicker, NameAsk, NameForm, Ticket,
};
use super::super::words::DriveSay;
use crate::row::RowRef;
use crate::ticket::Optimism;

// Why: one change on its way: a ticket for its answer, and the row drawn as
// it will be when the change shows on it.
pub(super) fn send<P: DrivePort>(
    port: &mut P,
    pending: Option<(RowRef, DrivePending)>,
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
    s.naming = TextEdit::new(name);
    s.sheet = DriveSheet::Name(NameForm { ask, error: None });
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
    let name = match checked(&s.naming.text) {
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
        NameAsk::NewDocument(kind) => send(port, None, |ticket| DriveRequest::CreateDocument {
            ticket,
            name,
            parent,
            kind,
        }),
        NameAsk::Rename(target) => {
            let unchanged = s.entry(target.id()).is_some_and(|e| e.name == name);
            if unchanged {
                return;
            }
            let pending = (target.id().clone(), DrivePending::Renamed(name.clone()));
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
        DriveIntent::AskNewDocument(kind) => ask_name(s, NameAsk::NewDocument(kind), ""),
        DriveIntent::AskRename(id) => {
            if let Some(entry) = s.entry(&id).cloned() {
                ask_name(s, NameAsk::Rename(entry.target()), &entry.name);
            }
        },
        _ => submit(port),
    }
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
            title: DriveNoticeTitle::Changed,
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
            let pending = leaves.then(|| (target.id().clone(), DrivePending::Removed));
            send(port, pending, |ticket| DriveRequest::Move {
                ticket,
                target,
                to,
            });
        }
    }
}

pub(super) fn selected_targets(s: &DriveState) -> Vec<Target> {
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
