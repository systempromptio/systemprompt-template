//! Moving through the Drive: the scope, a folder opened and left, the
//! search, the order, a row's menu and the selection.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::super::intent::DriveIntent;
use super::super::model::{Crumb, DriveScope, SortKey};
use super::super::port::{DrivePort, DriveRequest};
use super::super::state::{DriveSheet, DriveState};
use super::{read_afresh, reader};
use crate::row::RowRef;

// Why: another scope leaves the search, as a folder entered does.
pub(super) fn show<P: DrivePort>(port: &mut P, scope: DriveScope) {
    let s = port.drive();
    if s.scope == scope && s.trail.is_empty() {
        return;
    }
    s.scope = scope;
    s.trail.clear();
    leave_search(s);
    read_afresh(port);
}

fn leave_search(s: &mut DriveState) {
    s.search = TextEdit::default();
    s.query.clear();
}

// Why: a row pressed: picked while rows are being picked, else a folder
// is entered (leaving the search that found it) and a document is read.
pub(super) fn open<P: DrivePort>(port: &mut P, id: &RowRef) {
    let s = port.drive();
    let Some(entry) = s.entry(id).cloned() else {
        return;
    };
    if s.is_selecting() {
        toggle(s, id.clone());
        return;
    }
    s.sheet = DriveSheet::None;
    if entry.is_folder() {
        s.trail.push(Crumb {
            id: entry.id,
            name: entry.name,
        });
        leave_search(s);
        read_afresh(port);
    } else {
        reader::open(port, &entry);
    }
}

pub(super) fn open_crumb<P: DrivePort>(port: &mut P, to: Option<&RowRef>) {
    let s = port.drive();
    let keep = to.map_or(Some(0), |id| {
        s.trail.iter().position(|c| &c.id == id).map(|at| at + 1)
    });
    let Some(keep) = keep.filter(|keep| *keep < s.trail.len()) else {
        return;
    };
    s.trail.truncate(keep);
    read_afresh(port);
}

pub(super) fn up<P: DrivePort>(port: &mut P) {
    if port.drive().trail.pop().is_some() {
        read_afresh(port);
    }
}

pub(super) fn search<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let typed = s.search.text.trim().to_owned();
    if typed == s.query {
        return;
    }
    s.query = typed;
    read_afresh(port);
}

pub(super) fn clear_search<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let was = s.is_searching();
    leave_search(s);
    if was {
        read_afresh(port);
    }
}

// Why: the same key again turns the order round; a new key starts the way
// it reads best, names from A and changes from the latest.
pub(super) fn sort_by(s: &mut DriveState, key: SortKey) {
    if s.order.key == key {
        s.order.descending = !s.order.descending;
    } else {
        s.order.key = key;
        s.order.descending = key == SortKey::Modified;
    }
    s.sheet = DriveSheet::None;
}

pub(super) fn more<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    if !s.more || s.loading_more {
        return;
    }
    s.loading_more = true;
    port.request(DriveRequest::More);
}

pub(super) fn toggle_menu(s: &mut DriveState, id: RowRef) {
    s.sheet = match &s.sheet {
        DriveSheet::Menu(open) if open == &id => DriveSheet::None,
        _ => DriveSheet::Menu(id),
    };
}

fn toggle(s: &mut DriveState, id: RowRef) {
    let picked = s.selected.get_or_insert_with(Vec::new);
    match picked.iter().position(|held| held == &id) {
        Some(at) => {
            picked.remove(at);
        },
        None => picked.push(id),
    }
}

pub(super) fn select(s: &mut DriveState, intent: DriveIntent) {
    match intent {
        DriveIntent::Select(id) => {
            s.sheet = DriveSheet::None;
            s.selected = Some(vec![id]);
        },
        DriveIntent::ToggleSelect(id) => toggle(s, id),
        DriveIntent::SelectAll => {
            s.selected = Some(s.shown().into_iter().map(|entry| entry.id).collect());
        },
        _ => s.selected = None,
    }
}
