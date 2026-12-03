//! The open document: read as its kind reads, its comments sent and
//! settled, its revisions listed, looked at and restored.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::super::intent::DriveIntent;
use super::super::model::{Entry, EntryKind, Reading};
use super::super::port::{DrivePort, DriveRequest};
use super::super::state::{Body, DrivePage, DriveSheet, Reader};
use crate::row::RowRef;

// Why: a kind with nothing to read is said at once; the host is asked for
// the rest.
fn read_body<P: DrivePort>(port: &mut P, revision: Option<RowRef>) {
    let Some(reader) = port.drive().reader.as_mut() else {
        return;
    };
    reader.viewing.clone_from(&revision);
    if reader.kind.reading() == Reading::Unreadable {
        reader.body = Body::Unreadable;
        return;
    }
    reader.body = Body::Loading;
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
    let s = port.drive();
    s.page = DrivePage::Document(entry.id.clone());
    s.reader = Some(Reader {
        id: entry.id.clone(),
        name: entry.name.clone(),
        kind,
        ..Reader::default()
    });
    port.request(DriveRequest::Open(entry.id.clone()));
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

fn send_comment<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let Some(reader) = s.reader.as_mut() else {
        return;
    };
    let body = s.commenting.text.trim().to_owned();
    if body.is_empty() || reader.sending {
        return;
    }
    reader.sending = true;
    let id = reader.id.clone();
    port.request(DriveRequest::Comment { id, body });
}

// Why: resolved or reopened at once; a refusal reads the thread again.
fn settle<P: DrivePort>(port: &mut P, comment: RowRef) {
    let Some(reader) = port.drive().reader.as_mut() else {
        return;
    };
    let found = reader
        .comments
        .iter_mut()
        .flatten()
        .find(|held| held.id == comment);
    let Some(held) = found else {
        return;
    };
    let reopen = held.resolved;
    held.resolved = !reopen;
    let id = reader.id.clone();
    port.request(DriveRequest::SettleComment {
        id,
        comment,
        reopen,
    });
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

pub(super) fn commented<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    s.commenting = TextEdit::default();
    if let Some(reader) = s.reader.as_mut() {
        reader.sending = false;
    }
    reopen(port);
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
        DriveIntent::SendComment => send_comment(port),
        DriveIntent::SettleComment(comment) => settle(port, comment),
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
