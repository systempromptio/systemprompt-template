//! The open document's workspace built from what the Drive answered: its
//! body in the shape its format reads in, its index, its comment threads
//! anchored to paragraphs, its details and history.

use chrono::Utc;
use systemprompt_drive::view::DocumentItem;
use systemprompt_harness::client::screen::drive::AnchorChoice;
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::client::DriveComment;
use systemprompt_ui_views::components::mention_field::Person;
use systemprompt_ui_views::drive::workspace::{
    BarMenus, DocBody, DocHeading, DocPanes, DocPresence, DocThread, DocThreads, ThreadAnchor,
    WorkspaceDocument,
};
use systemprompt_ui_views::drive::{CommentLine, PreviewBody, ThreadAct};
use systemprompt_ui_views::editor::DocSave;
use systemprompt_ui_views::editor::collab::CollabPeer;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::super::super::destinations::drive_model::when;
use super::super::actions::DriveAbility;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocFace {
    Workspace,
    Live,
    Sheet,
    Slides,
}

fn item<'a>(app: &'a LiveApp, id: &DocumentId) -> Option<&'a DocumentItem> {
    app.drive.actions.items.iter().find(|i| &i.id == id)
}

fn format_of(app: &LiveApp, id: &DocumentId) -> (String, String) {
    if let Some(detail) = app
        .drive
        .actions
        .open
        .as_ref()
        .filter(|d| &d.document.id == id)
    {
        return (
            detail.document.format.clone(),
            detail.document.mime_type.clone(),
        );
    }
    item(app, id).map_or_else(Default::default, |i| {
        (i.format.clone(), i.mime_type.clone())
    })
}

#[must_use]
pub(crate) fn face(app: &LiveApp, id: &DocumentId) -> DocFace {
    let (format, mime) = format_of(app, id);
    if format == "html" || mime == "text/html" {
        DocFace::Live
    } else if matches!(format.as_str(), "xlsx" | "ods") || mime.contains("spreadsheet") {
        DocFace::Sheet
    } else if matches!(format.as_str(), "pptx" | "odp") || mime.contains("presentation") {
        DocFace::Slides
    } else {
        DocFace::Workspace
    }
}

#[must_use]
pub(crate) fn is_pdf(app: &LiveApp, id: &DocumentId) -> bool {
    let (format, mime) = format_of(app, id);
    format == "pdf" || mime == "application/pdf"
}

fn paragraphs(text: &str) -> Vec<String> {
    text.split("\n\n")
        .map(str::to_owned)
        .filter(|p| !p.trim().is_empty())
        .collect()
}

fn body(app: &LiveApp, id: &DocumentId) -> DocBody {
    let (_, mime) = format_of(app, id);
    if is_pdf(app, id) {
        return super::slots::pdf_body(app.drive.ui.pdf.shown());
    }
    if mime.starts_with("image/") {
        return DocBody::Image(None);
    }
    match app.drive.page.preview.as_ref().map(|p| &p.body) {
        None | Some(PreviewBody::Loading) => DocBody::Loading,
        Some(PreviewBody::Markdown { source, .. }) => DocBody::Markdown(paragraphs(source)),
        Some(PreviewBody::Text(text)) => DocBody::Text(paragraphs(text)),
        Some(PreviewBody::None) => DocBody::Unknown,
        Some(PreviewBody::Failed { cause }) => DocBody::Failed {
            cause: cause.clone(),
        },
    }
}

fn outline(body: &DocBody) -> Vec<DocHeading> {
    let (DocBody::Markdown(paras) | DocBody::Text(paras)) = body else {
        return Vec::new();
    };
    paras
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let level = p.chars().take_while(|c| *c == '#').count();
            let text = p.trim_start_matches('#').trim();
            (level > 0 && !text.is_empty()).then(|| DocHeading {
                id: RowRef(i.to_string()),
                level: u8::try_from(level).unwrap_or(u8::MAX),
                text: text.to_owned(),
            })
        })
        .collect()
}

fn anchors(app: &LiveApp) -> &[AnchorChoice] {
    app.drive
        .open
        .as_ref()
        .and_then(|o| o.read.as_ref())
        .and_then(|r| r.text.as_ref().ok())
        .map_or(&[], |t| t.anchors.as_slice())
}

fn line(comment: &DriveComment) -> CommentLine {
    CommentLine {
        id: RowRef(comment.id.to_string()),
        author: comment
            .author_name
            .clone()
            .unwrap_or_else(|| comment.author_user_id.to_string()),
        body: comment.body.clone(),
        when: when(&comment.created_at, Utc::now()),
    }
}

fn threads(app: &LiveApp) -> DocThreads {
    let ui = &app.drive.ui.workspace;
    if !ui.threads_read {
        return DocThreads::Loading;
    }
    let comments = &app.drive.actions.comments;
    let marks = anchors(app);
    let list = comments
        .iter()
        .filter(|c| c.parent_id.is_none())
        .map(|root| {
            let id = RowRef(root.id.to_string());
            let replies = comments
                .iter()
                .filter(|c| c.parent_id.as_ref() == Some(&root.id));
            DocThread {
                anchor: root.anchor.as_ref().map(|a| ThreadAnchor {
                    paragraph: marks.iter().position(|m| m.node == a.node),
                    quote: a.find.clone().unwrap_or_default(),
                }),
                comments: std::iter::once(root).chain(replies).map(line).collect(),
                resolved: root.resolved_at.is_some(),
                replying: ui.replying.as_ref() == Some(&id),
                reply: ThreadAct::Idle,
                resolve: ThreadAct::Idle,
                id,
            }
        })
        .collect();
    DocThreads::Ready(list)
}

#[must_use]
pub(crate) fn document(app: &LiveApp, id: &DocumentId, name: &str) -> WorkspaceDocument {
    let ui = &app.drive.ui.workspace;
    let abilities = app.drive.actions.abilities(id);
    let body = body(app, id);
    let preview = app.drive.page.preview.as_ref();
    WorkspaceDocument {
        id: RowRef(id.to_string()),
        name: name.to_owned(),
        locale: app.locale,
        presence: peers(app, id)
            .into_iter()
            .map(|p| DocPresence {
                id: RowRef(p.key.row()),
                name: p.state.name.clone(),
            })
            .collect(),
        can_comment: abilities.allows(DriveAbility::Comment),
        can_share: abilities.allows(DriveAbility::Share),
        can_rename: abilities.allows(DriveAbility::Rename),
        can_move: abilities.allows(DriveAbility::Move),
        can_restore: abilities.allows(DriveAbility::Restore),
        head: head(app, id),
        outline: outline(&body),
        reading: ui.reading,
        threads: threads(app),
        filter: ui.filter,
        comment: ThreadAct::Idle,
        people: app
            .drive
            .actions
            .people
            .iter()
            .map(|p| Person {
                id: p.user_id.to_string(),
                name: p.name.clone().unwrap_or_else(|| p.user_id.to_string()),
            })
            .collect(),
        facts: preview.map(|p| p.facts.clone()).unwrap_or_default(),
        revisions: preview.map(|p| p.revisions.clone()).unwrap_or_default(),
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

fn head(app: &LiveApp, id: &DocumentId) -> Option<RowRef> {
    app.drive
        .open
        .as_ref()
        .filter(|o| &o.id == id)
        .and_then(|o| o.read.as_ref())
        .and_then(|r| r.detail.as_ref().ok())
        .map(|d| RowRef(d.head.id.to_string()))
}

// Why: the badge names the format as the file does, its extension in
// capitals; a document with no format named shows none.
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

// Why: the node a new comment on a paragraph is pinned to.
#[must_use]
pub(crate) fn anchor_of(app: &LiveApp, paragraph: usize) -> Option<String> {
    anchors(app).get(paragraph).map(|a| a.node.clone())
}

// Why: the people a share search found, as the invite field offers them.
#[must_use]
pub(crate) fn found(app: &LiveApp) -> Vec<Person> {
    app.drive
        .actions
        .found
        .iter()
        .map(|p| Person {
            id: p.user_id.to_string(),
            name: p.name.clone().unwrap_or_else(|| p.user_id.to_string()),
        })
        .collect()
}
