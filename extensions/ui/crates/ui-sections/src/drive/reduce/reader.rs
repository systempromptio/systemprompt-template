//! The open document: opened from a row or by the host, read as its kind
//! reads, its revisions listed, looked at and restored.

use super::super::intent::DriveIntent;
use super::super::model::{DocKind, Entry, EntryKind, Reading};
use super::super::port::{DrivePort, DriveRequest};
use super::super::state::{DriveBody, DrivePage, DriveSheet, Reader};
use crate::row::RowRef;

// Why: a kind with nothing to read is said at once; the host is asked for
// the rest.
fn read_body<P: DrivePort>(port: &mut P, revision: Option<RowRef>) {
    let Some(reader) = port.drive().reader.as_mut() else {
        return;
    };
    reader.viewing.clone_from(&revision);
    if reader.kind.reading() == Reading::Unreadable {
        reader.body = DriveBody::Unreadable;
        return;
    }
    reader.body = DriveBody::Loading;
    let request = DriveRequest::Body {
        id: reader.id.clone(),
        kind: reader.kind,
        revision,
    };
    port.request(request);
}

pub(super) fn open<P: DrivePort>(port: &mut P, entry: &Entry) {
    let EntryKind::Document(kind) = entry.kind else {
        return;
    };
    open_document(port, entry.id.clone(), entry.name.clone(), kind);
}

// Why: a document the host opens itself (a tab, a link, a conversation's
// reference) is the open document as one opened from a row is; the one
// already open is left as it stands.
pub fn open_document<P: DrivePort>(port: &mut P, id: RowRef, name: String, kind: DocKind) {
    let s = port.drive();
    if s.reader.as_ref().is_some_and(|r| r.id == id) {
        s.page = DrivePage::Document(id);
        return;
    }
    s.page = DrivePage::Document(id.clone());
    s.reader = Some(Reader {
        id: id.clone(),
        name,
        kind,
        ..Reader::default()
    });
    s.replying = systemprompt_ui_components::theme::rune::TextEdit::default();
    port.request(DriveRequest::Open(id));
    read_body(port, None);
}

// Why: the document's facts and comments read again, after a change to them.
pub(super) fn reopen<P: DrivePort>(port: &mut P) {
    if let Some(id) = port.drive().reader.as_ref().map(|r| r.id.clone()) {
        port.request(DriveRequest::Open(id));
    }
}

pub(super) fn reread<P: DrivePort>(port: &mut P) {
    reopen(port);
    read_body(port, None);
}

fn show_revisions<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let Some(reader) = s.reader.as_mut() else {
        return;
    };
    s.sheet = DriveSheet::Revisions;
    reader.revisions_failed = None;
    if reader.revisions.is_none() {
        let id = reader.id.clone();
        port.request(DriveRequest::Revisions(id));
    }
}

fn restore<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let DriveSheet::RestoreRevision(revision) = std::mem::take(&mut s.sheet) else {
        return;
    };
    let Some(reader) = s.reader.as_ref() else {
        return;
    };
    let request = DriveRequest::RestoreRevision {
        id: reader.id.clone(),
        revision,
        head: reader.opened.as_ref().map(|opened| opened.head.clone()),
    };
    port.request(request);
}

pub(super) fn dispatch<P: DrivePort>(port: &mut P, intent: DriveIntent) {
    match intent {
        DriveIntent::RetryBody => {
            let at = port.drive().reader.as_ref().and_then(|r| r.viewing.clone());
            read_body(port, at);
        },
        DriveIntent::ShowComments => {
            let s = port.drive();
            if s.reader.is_some() {
                s.sheet = DriveSheet::Comments;
            }
        },
        DriveIntent::ShowRevisions => show_revisions(port),
        DriveIntent::ViewRevision(revision) => {
            port.drive().sheet = DriveSheet::None;
            read_body(port, revision);
        },
        DriveIntent::AskRestoreRevision(revision) => {
            port.drive().sheet = DriveSheet::RestoreRevision(revision);
        },
        _ => restore(port),
    }
}
