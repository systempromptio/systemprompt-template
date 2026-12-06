//! The open document's comment threads: a comment pinned where the person
//! asked, a reply to a thread, a thread resolved or reopened ahead of the
//! host and put back when it refuses, and which threads are listed.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::super::intent::DriveIntent;
use super::super::port::{DriveAsked, DrivePort, DriveRequest};
use super::super::problem::{DriveNotice, DriveNoticeTitle, DriveProblem};
use super::super::state::DriveState;
use super::reader::reopen;
use crate::row::RowRef;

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
    let anchor = reader.anchor.take();
    port.request(DriveRequest::Comment { id, body, anchor });
}

fn send_reply<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let Some(reader) = s.reader.as_mut() else {
        return;
    };
    let body = s.replying.text.trim().to_owned();
    let Some(parent) = reader.replying.clone() else {
        return;
    };
    if body.is_empty() || reader.answering {
        return;
    }
    reader.answering = true;
    let id = reader.id.clone();
    port.request(DriveRequest::Reply { id, parent, body });
}

// Why: resolved or reopened at once, and kept as settling until the host
// answers, so a refusal puts it back.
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
    reader.settling.push(comment.clone());
    let id = reader.id.clone();
    port.request(DriveRequest::SettleComment {
        id,
        comment,
        reopen,
    });
}

fn reply_to(s: &mut DriveState, comment: Option<RowRef>) {
    s.replying = TextEdit::default();
    if let Some(reader) = s.reader.as_mut() {
        reader.replying = comment;
    }
}

pub(super) fn dispatch<P: DrivePort>(port: &mut P, intent: DriveIntent) {
    match intent {
        DriveIntent::CommentOn(anchor) => {
            if let Some(reader) = port.drive().reader.as_mut() {
                reader.anchor = anchor;
            }
        },
        DriveIntent::SendComment => send_comment(port),
        DriveIntent::SettleComment(comment) => settle(port, comment),
        DriveIntent::ReplyTo(comment) => reply_to(port.drive(), Some(comment)),
        DriveIntent::CancelReply => reply_to(port.drive(), None),
        DriveIntent::SendReply => send_reply(port),
        DriveIntent::FilterComments(filter) => {
            if let Some(reader) = port.drive().reader.as_mut() {
                reader.filter = filter;
            }
        },
        _ => {},
    }
}

pub(super) fn commented<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    s.commenting = TextEdit::default();
    if let Some(reader) = s.reader.as_mut() {
        reader.sending = false;
    }
    reopen(port);
}

pub(super) fn replied<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    s.replying = TextEdit::default();
    if let Some(reader) = s.reader.as_mut() {
        reader.answering = false;
        reader.replying = None;
    }
    reopen(port);
}

// Why: a refused comment or reply keeps what was typed so it can be sent
// again; a refused settle puts each thread back as it was.
pub(super) fn refused<P: DrivePort>(port: &mut P, asked: DriveAsked, problem: DriveProblem) {
    let s = port.drive();
    let settle = asked == DriveAsked::Settle;
    if let Some(reader) = s.reader.as_mut() {
        match asked {
            DriveAsked::Reply => reader.answering = false,
            DriveAsked::Comment => reader.sending = false,
            _ => {},
        }
        if settle {
            let back = std::mem::take(&mut reader.settling);
            for held in reader.comments.iter_mut().flatten() {
                if back.contains(&held.id) {
                    held.resolved = !held.resolved;
                }
            }
        }
    }
    s.notice = Some(DriveNotice {
        title: DriveNoticeTitle::Commented,
        problem,
    });
    if !settle {
        reopen(port);
    }
}
