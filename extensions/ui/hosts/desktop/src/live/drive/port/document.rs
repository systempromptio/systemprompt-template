//! The open document's body, revisions, comments, replies and presence
//! carried out for the section. The window's preview read answers the body
//! and the revision list; a sheet, a deck and a live page are drawn by the
//! window's own desks, so their body is answered as the host's; the actions
//! answer comments and replies; who else has it open is named from the
//! live edit session.

use systemprompt_identifiers::{DocumentCommentId, DocumentId};
use systemprompt_models::documents::client::{DriveAnchor, DriveComment, DriveRevision};
use systemprompt_ui_screens::build::drive::AnchorChoice;
use systemprompt_ui_sections::drive::model::{Comment, DocKind, EntryKind, Revision};
use systemprompt_ui_sections::drive::{
    DriveAnswer as Answer, DriveAsked, DriveBody, DriveCapability, DriveProblem as Problem, answer,
    open_document,
};
use systemprompt_ui_sections::row::RowRef;

use super::super::actions::DriveRequest;
use super::carry::push;
use super::entries::{owner, when};
use super::{Waited, document_id, gone, problem, refuse, row, session, wait};
use crate::live::destinations::drive::{DriveEffect, PreviewRead};
use crate::live::{Effect, LiveApp};

fn is_live(app: &LiveApp, id: &DocumentId) -> bool {
    app.drive
        .actions
        .open
        .as_ref()
        .filter(|d| &d.document.id == id)
        .is_some_and(|d| d.document.format == "html" || d.document.mime_type == "text/html")
}

// Why: a workbook and a deck open in the window's desks; a CSV or TSV holds
// no workbook the instance opens a live session on, so it reads as text.
fn is_desk(app: &LiveApp, id: &DocumentId, kind: DocKind) -> bool {
    match kind {
        DocKind::Slides => true,
        DocKind::Sheet => !super::super::ui::is_delimited(app, id),
        _ => false,
    }
}

// Why: a file of no known kind whose read failed or came back as bytes
// that are not text is a binary; it is offered for download, never as a
// failed open.
fn binary(kind: DocKind, read: &PreviewRead) -> bool {
    use systemprompt_ui_screens::build::drive::DriveFailure as F;

    use crate::live::destinations::drive::DriveProblem as Heard;
    if kind != DocKind::Other {
        return false;
    }
    match &read.text {
        Ok(text) => text.markdown.contains('\0'),
        Err(fault) => matches!(fault, Heard::Failed(F::Failed | F::Invalid)),
    }
}

// Why: a document the window opens (a row, a tab, a link) is the section's
// open document afresh, its kind as the list named it or else as its name
// does.
pub(crate) fn open(app: &mut LiveApp, id: &DocumentId, name: &str) {
    let at = row(id);
    let listed = app.drive.section.entry(&at).and_then(|e| match e.kind {
        EntryKind::Document(kind) => Some(kind),
        EntryKind::Folder => None,
    });
    let held = app
        .drive
        .actions
        .items
        .iter()
        .find(|i| &i.id == id)
        .map(|i| DocKind::of(&i.format, &i.mime_type));
    let kind = listed
        .or(held)
        .unwrap_or_else(|| DocKind::of(name.rsplit_once('.').map_or("", |(_, ext)| ext), ""));
    app.drive.section.reader = None;
    session(app).previewing = None;
    open_document(app, at, name.to_owned(), kind);
}

// Why: one preview read in flight per document; its answer feeds the body,
// the revisions and the anchors a comment can take.
fn preview(app: &mut LiveApp, id: DocumentId) {
    if session(app).previewing.as_ref() == Some(&id) {
        return;
    }
    session(app).previewing = Some(id.clone());
    app.push(Effect::Drive(DriveEffect::Preview(id)));
}

pub(super) fn opened(app: &mut LiveApp, at: &RowRef) {
    let Some(id) = document_id(at) else {
        return refuse(app, DriveAsked::Open, gone());
    };
    push(app, DriveRequest::Open(id.clone()));
    push(app, DriveRequest::Comments(id.clone()));
    let unread = app
        .drive
        .section
        .reader
        .as_ref()
        .is_some_and(|r| &r.id == at && r.revisions.is_none());
    if unread {
        preview(app, id);
    }
}

pub(super) fn body(app: &mut LiveApp, at: RowRef, kind: DocKind, revision: Option<&RowRef>) {
    let Some(id) = document_id(&at) else {
        return refuse(app, DriveAsked::Body, gone());
    };
    if is_desk(app, &id, kind) || is_live(app, &id) {
        let body = DriveBody::Desk(kind);
        return answer(app, Answer::Body { id: at, body });
    }
    if revision.is_some() {
        let capability = DriveCapability::Revisions;
        return refuse(app, DriveAsked::Body, Problem::Withheld { capability });
    }
    preview(app, id);
}

pub(super) fn revisions(app: &mut LiveApp, at: &RowRef) {
    let Some(id) = document_id(at) else {
        return refuse(app, DriveAsked::Revisions, gone());
    };
    let held = app
        .drive
        .open
        .as_ref()
        .filter(|o| o.id == id)
        .and_then(|o| o.read.clone());
    match held {
        Some(read) => previewed(app, &id, &read),
        None => preview(app, id),
    }
}

fn revision(app: &LiveApp, r: &DriveRevision) -> Revision {
    let named = owner(app, &r.author_user_id);
    Revision {
        id: row(&r.id),
        author: if named.is_empty() {
            r.actor_kind.clone()
        } else {
            named
        },
        message: r.message.clone().or_else(|| Some(r.origin_kind.clone())),
        at: when(&r.created_at),
        by_agent: r.actor_kind == "agent",
    }
}

// Why: a picture, a PDF or an archive is drawn by the window itself; the
// preview answers their revisions, never a body over what the section said.
pub(crate) fn previewed(app: &mut LiveApp, id: &DocumentId, read: &PreviewRead) {
    if session(app).previewing.as_ref() == Some(id) {
        session(app).previewing = None;
    }
    let at = row(id);
    let Some((kind, body)) = app
        .drive
        .section
        .reader
        .as_ref()
        .filter(|r| r.id == at)
        .map(|r| (r.kind, r.body.clone()))
    else {
        return;
    };
    let html = read
        .detail
        .as_ref()
        .is_ok_and(|d| d.document.format == "html" || d.document.mime_type == "text/html");
    let next = if html || is_desk(app, id, kind) {
        Some(DriveBody::Desk(kind))
    } else if body == DriveBody::Unreadable {
        None
    } else if binary(kind, read) {
        Some(DriveBody::Unreadable)
    } else {
        Some(match &read.text {
            Ok(text) => {
                session(app).anchors.clone_from(&text.anchors);
                if matches!(kind, DocKind::Markdown | DocKind::Word) {
                    DriveBody::Markdown(text.markdown.clone())
                } else {
                    DriveBody::Text(text.markdown.clone())
                }
            },
            Err(fault) => DriveBody::Failed(problem(*fault)),
        })
    };
    if let Some(body) = next {
        answer(
            app,
            Answer::Body {
                id: at.clone(),
                body,
            },
        );
    }
    match &read.revisions {
        Ok(list) => {
            let revisions = list.iter().map(|r| revision(app, r)).collect();
            answer(app, Answer::Revisions { id: at, revisions });
        },
        Err(fault) => refuse(app, DriveAsked::Revisions, problem(*fault)),
    }
}

#[must_use]
pub(crate) fn comment(c: &DriveComment) -> Comment {
    Comment {
        id: row(&c.id),
        author: c
            .author_name
            .clone()
            .unwrap_or_else(|| c.author_user_id.to_string()),
        body: c.body.clone(),
        at: when(&c.created_at),
        resolved: c.resolved_at.is_some(),
        reply: c.parent_id.is_some(),
        anchor: c.anchor.as_ref().map(|a| a.node.clone()),
        parent: c.parent_id.as_ref().map(row),
    }
}

// Why: the paragraphs a comment can be pinned to, as the last preview read
// named them.
#[must_use]
pub(crate) fn anchors(app: &LiveApp) -> &[AnchorChoice] {
    &app.drive.session.anchors
}

pub(super) fn send_comment(app: &mut LiveApp, at: &RowRef, body: String, anchor: Option<String>) {
    let Some(id) = document_id(at) else {
        return refuse(app, DriveAsked::Comment, gone());
    };
    wait(app, Waited::Comment(id.clone()), None);
    let anchor = anchor.map(|node| DriveAnchor { node, find: None });
    push(
        app,
        DriveRequest::Comment {
            id,
            body,
            anchor,
            context: None,
        },
    );
}

pub(super) fn send_reply(app: &mut LiveApp, at: &RowRef, parent: &RowRef, body: String) {
    let id = document_id(at);
    // Why: discard-ok: a malformed parent id refuses as gone.
    let parent = DocumentCommentId::try_new(parent.0.clone()).ok();
    let Some((id, parent)) = id.zip(parent) else {
        return refuse(app, DriveAsked::Reply, gone());
    };
    wait(app, Waited::Reply(id.clone()), None);
    push(
        app,
        DriveRequest::Reply {
            id,
            parent,
            body,
            context: None,
        },
    );
}

// Why: the names of who else is in the open document's live session now;
// the section is told only when they change.
pub(crate) fn presence(app: &mut LiveApp) {
    let Some(at) = app.drive.section.reader.as_ref().map(|r| r.id.clone()) else {
        return;
    };
    let editors: Vec<String> = app
        .drive
        .ui
        .edit
        .live
        .as_ref()
        .filter(|l| row(&l.id) == at)
        .map(|l| {
            l.roster
                .visible(l.clock())
                .into_iter()
                .map(|p| p.state.name.clone())
                .collect()
        })
        .unwrap_or_default();
    let same = app
        .drive
        .section
        .reader
        .as_ref()
        .is_some_and(|r| r.editors == editors);
    if !same {
        answer(app, Answer::Presence { id: at, editors });
    }
}
