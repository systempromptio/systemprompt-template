//! The open document's workspace built from the Drive section's reader:
//! its body in the shape its format reads in (a PDF and a picture as the
//! window draws them), its index, its comment threads anchored to
//! paragraphs, its details and history, and who else has it open.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_sections::drive::model::{Access, DocKind};
use systemprompt_ui_sections::drive::{DriveBody, DriveProblem as SectionProblem, Reader};
use systemprompt_ui_views::components::mention_field::Person;
use systemprompt_ui_views::drive::workspace::{
    BarMenus, CommentPopup, DocBody, DocHeading, DocPanes, DocPresence, WorkspaceDocument,
};
use systemprompt_ui_views::editor::DocSave;
use systemprompt_ui_views::editor::collab::CollabPeer;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::super::port::anchors;
use super::workspace_live;
use super::workspace_threads::{facts, filter, live_marks, read_names, revisions, threads};

#[path = "workspace_text.rs"]
mod text;
use text::{page_text, paragraphs};

#[path = "workspace_found.rs"]
mod found_people;
pub(crate) use found_people::found;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocFace {
    Workspace,
    Live,
    Sheet,
    Slides,
}

// Why: the format as the opened document states it, else as the listing
// named it, so a desk opens before the document's own read answers.
fn format_of(app: &LiveApp, id: &DocumentId) -> (String, String) {
    let actions = &app.drive.actions;
    if let Some(d) = actions.open.as_ref().filter(|d| &d.document.id == id) {
        return (d.document.format.clone(), d.document.mime_type.clone());
    }
    actions
        .items
        .iter()
        .find(|i| &i.id == id)
        .map(|i| (i.format.clone(), i.mime_type.clone()))
        .unwrap_or_default()
}

// Why: the kind the section holds of the document, from the reader once it
// is open and from the list before.
fn kind_of(app: &LiveApp, id: &DocumentId) -> DocKind {
    let at = RowRef(id.to_string());
    let s = &app.drive.section;
    if let Some(reader) = s.reader.as_ref().filter(|r| r.id == at) {
        return reader.opened.as_ref().map_or(reader.kind, |o| o.kind);
    }
    s.entry(&at)
        .and_then(|e| match e.kind {
            systemprompt_ui_sections::drive::model::EntryKind::Document(kind) => Some(kind),
            systemprompt_ui_sections::drive::model::EntryKind::Folder => None,
        })
        .unwrap_or_default()
}

#[must_use]
pub(crate) fn face(app: &LiveApp, id: &DocumentId) -> DocFace {
    let (format, mime) = format_of(app, id);
    let kind = if format.is_empty() && mime.is_empty() {
        kind_of(app, id)
    } else {
        DocKind::of(&format, &mime)
    };
    if format == "html" || mime == "text/html" {
        DocFace::Live
    } else if kind == DocKind::Sheet && !delimited(&format, &mime) {
        DocFace::Sheet
    } else if kind == DocKind::Slides {
        DocFace::Slides
    } else {
        DocFace::Workspace
    }
}

fn delimited(format: &str, mime: &str) -> bool {
    matches!(format, "csv" | "tsv") || matches!(mime, "text/csv" | "text/tab-separated-values")
}

// Why: a CSV or TSV is a sheet by kind, but the instance opens no live
// workbook on one, so it reads as text in the workspace.
#[must_use]
pub(crate) fn is_delimited(app: &LiveApp, id: &DocumentId) -> bool {
    let (format, mime) = format_of(app, id);
    delimited(&format, &mime)
}

#[must_use]
pub(crate) fn is_pdf(app: &LiveApp, id: &DocumentId) -> bool {
    let (format, mime) = format_of(app, id);
    format == "pdf" || mime == "application/pdf" || kind_of(app, id) == DocKind::Pdf
}

fn is_image(app: &LiveApp, id: &DocumentId) -> bool {
    format_of(app, id).1.starts_with("image/") || kind_of(app, id) == DocKind::Image
}


#[must_use]
pub(crate) fn reader<'a>(app: &'a LiveApp, id: &DocumentId) -> Option<&'a Reader> {
    let at = RowRef(id.to_string());
    app.drive.section.reader.as_ref().filter(|r| r.id == at)
}

fn body(app: &LiveApp, id: &DocumentId) -> DocBody {
    if is_pdf(app, id) {
        return super::slots::pdf_body(app.drive.ui.pdf.shown());
    }
    if is_image(app, id) {
        return DocBody::Image(None);
    }
    match reader(app, id).map(|r| &r.body) {
        None | Some(DriveBody::Loading) => DocBody::Loading,
        Some(DriveBody::Markdown(text) | DriveBody::Text(text)) if text.trim().is_empty() => {
            DocBody::Markdown(Vec::new())
        },
        Some(DriveBody::Markdown(text)) => DocBody::Markdown(paragraphs(text)),
        Some(DriveBody::Text(text)) => {
            let (format, mime) = format_of(app, id);
            let name = super::text_view::name_of(app, id);
            super::text_view::body(text, &name, (format.as_str(), mime.as_str()), app.locale)
        },
        Some(DriveBody::Page(page)) => DocBody::Markdown(paragraphs(&page_text(&page.html))),
        Some(DriveBody::Desk(_)) => DocBody::Loading,
        Some(DriveBody::Unreadable) => DocBody::Unknown,
        Some(DriveBody::Failed(problem @ SectionProblem::MissingFile)) => DocBody::Missing {
            cause: problem.text(app.locale),
        },
        Some(DriveBody::Failed(problem)) => DocBody::Failed {
            cause: problem.text(app.locale),
        },
    }
}

fn outline(body: &DocBody) -> Vec<DocHeading> {
    super::workspace_outline::headings(body)
}

// Why: what the person may do follows the access the opened document
// states; nothing is offered before it answers.
fn access(app: &LiveApp, id: &DocumentId) -> Option<Access> {
    reader(app, id)
        .and_then(|r| r.opened.as_ref())
        .map(|o| o.access)
}

fn people(app: &LiveApp) -> Vec<Person> {
    app.drive
        .actions
        .people
        .iter()
        .map(|p| Person {
            id: p.user_id.to_string(),
            name: p.name.clone().unwrap_or_else(|| p.user_id.to_string()),
        })
        .collect()
}

// Why: a person the Drive names without an access on the document cannot
// see it; a reply mentioning them shares it with them.
fn unshared(app: &LiveApp) -> Vec<String> {
    app.drive
        .actions
        .people
        .iter()
        .filter(|p| p.access.is_none())
        .map(|p| p.user_id.to_string())
        .collect()
}

#[must_use]
pub(crate) fn document(app: &LiveApp, id: &DocumentId, name: &str) -> WorkspaceDocument {
    let ui = &app.drive.ui.workspace;
    let level = access(app, id);
    let allows = |at: Access| level.is_some_and(|held| held >= at);
    let body = body(app, id);
    let held = reader(app, id);
    let (outline, reading) =
        workspace_live::outline(app, id).unwrap_or_else(|| (outline(&body), ui.reading));
    let live = live_marks(app, id);
    // Why: while the editor is the body a thread is anchored to the block
    // its node names, so its mark sits beside that block; a node no block
    // holds sits beside the block that opens as the last read's line did,
    // and is gone without one, never a place in the last read's paragraphs.
    let threads = if workspace_live::joined(app, id) {
        threads(held, &live, &read_names(anchors(app), &live))
    } else {
        threads(held, anchors(app), &live)
    };
    // Why: a popup whose thread is not in the list closes; it never turns
    // into a new comment on that paragraph.
    let gone = ui
        .popup_thread
        .as_ref()
        .is_some_and(|at| !threads.list().iter().any(|th| &th.id == at));
    WorkspaceDocument {
        id: RowRef(id.to_string()),
        name: held.map_or_else(|| name.to_owned(), |r| r.name.clone()),
        locale: app.locale,
        presence: held
            .map(|r| r.editors.as_slice())
            .unwrap_or_default()
            .iter()
            .map(|name| DocPresence {
                id: RowRef(name.clone()),
                name: name.clone(),
            })
            .collect(),
        can_comment: allows(Access::Comment),
        can_share: allows(Access::Share),
        can_rename: allows(Access::Edit),
        can_move: allows(Access::Edit),
        can_restore: allows(Access::Edit),
        head: held
            .and_then(|r| r.opened.as_ref())
            .map(|o| RowRef(o.head.0.clone())),
        outline,
        reading,
        blocks: workspace_live::blocks(app, id, &body),
        focus: workspace_live::focus(app, id),
        threads,
        filter: filter(held),
        comment: super::workspace_threads::sending(held),
        popup: ui
            .comment_on
            .filter(|_| ui.popup.spot().is_some() && !gone)
            .map(|paragraph| CommentPopup {
                paragraph,
                thread: ui.popup_thread.clone(),
            }),
        selected: ui.selected.clone(),
        people: people(app),
        unshared: unshared(app),
        facts: facts(app, held),
        revisions: revisions(held),
        panes: DocPanes {
            presenting: ui.presenting,
            ..ui.panes
        },
        format: badge(app, id),
        save: save(app, id),
        menus: BarMenus {
            name: ui.name_menu,
            more: ui.more,
        },
        body,
    }
}

// Why: the badge names the format as the file does, its extension in
// capitals; a document whose format is not read yet shows none.
fn badge(app: &LiveApp, id: &DocumentId) -> String {
    format_of(app, id).0.to_uppercase()
}

fn save(app: &LiveApp, id: &DocumentId) -> Option<DocSave> {
    let edit = &app.drive.ui.edit;
    edit.live
        .as_ref()
        .filter(|l| &l.id == id)
        .map(|_| edit.chrome.save)
}

// Why: the others in the document's live edit session now; only the open
// document has one, so every other document has none.
#[must_use]
pub(crate) fn peers<'a>(app: &'a LiveApp, id: &DocumentId) -> Vec<&'a CollabPeer> {
    app.drive
        .ui
        .edit
        .live
        .as_ref()
        .filter(|l| &l.id == id)
        .map(|l| l.roster.visible(l.clock()))
        .unwrap_or_default()
}

// Why: the node a new comment on a paragraph is pinned to; while the
// editor is the body the paragraph is its block.
#[must_use]
pub(crate) fn anchor_of(app: &LiveApp, paragraph: usize) -> Option<String> {
    let open = app.drive.open.as_ref().map(|o| o.id.clone());
    if let Some(id) = open.filter(|id| workspace_live::joined(app, id)) {
        return live_marks(app, &id)
            .get(paragraph)
            .filter(|m| !m.node.is_empty())
            .map(|m| m.node.clone());
    }
    anchors(app).get(paragraph).map(|a| a.node.clone())
}
