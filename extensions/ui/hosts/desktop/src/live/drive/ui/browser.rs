//! The Drive browser's page built from the actions' listing, and each of
//! its presses carried out.

use chrono::Utc;
use systemprompt_drive::view::DocumentItem;
use systemprompt_harness::client::screen::drive::{DriveFailure, FolderNode, web_link};
use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_models::documents::client::DriveScope;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::DriveRead;
use systemprompt_ui_views::drive::browser::{
    BrowserItem, BrowserPage, BrowserScope, BrowserSort, BrowserUpload, DocType, Editing,
    FolderChoice, Owner, Thumb, UploadState,
};
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::destinations::drive::{DriveProblem, words};
use super::super::super::destinations::drive_model::when;
use super::super::super::{Effect, LiveApp, work};
use super::super::actions::{DriveAbility, DriveRequest, UploadFault, UploadStage, UploadTicket};
use super::picks;

fn doc_type(item: &DocumentItem) -> DocType {
    let mime = item.mime_type.as_str();
    match item.format.as_str() {
        "markdown" | "md" => DocType::Markdown,
        "html" => DocType::Html,
        "pdf" => DocType::Pdf,
        "sheet" | "csv" | "xlsx" => DocType::Sheet,
        "slides" | "pptx" => DocType::Slides,
        "document" | "docx" | "text" => DocType::Document,
        _ if mime.starts_with("image/") => DocType::Image,
        _ if mime == "application/pdf" => DocType::Pdf,
        _ => DocType::Other,
    }
}

fn item(app: &LiveApp, doc: &DocumentItem) -> BrowserItem {
    let actions = &app.drive.actions;
    let owner = if doc.my_access.as_deref() == Some("owner") {
        Owner::Me
    } else {
        Owner::Person(doc.my_access.clone().unwrap_or_default())
    };
    let thumb = if actions.thumbnails.iter().any(|(id, _, _)| id == &doc.id) {
        Thumb::Ready
    } else {
        Thumb::None
    };
    BrowserItem {
        id: RowRef(doc.id.to_string()),
        name: doc.name.clone(),
        kind: doc_type(doc),
        owner,
        modified: when(&doc.updated_at, Utc::now()),
        trashed: false,
        can_edit: actions.abilities(&doc.id).allows(DriveAbility::Rename),
        thumb,
    }
}

fn upload(item: &super::super::actions::DriveUploadItem) -> BrowserUpload {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a share of a file's bytes, drawn as a bar"
    )]
    let state = match &item.stage {
        UploadStage::Queued => UploadState::Sending { fraction: 0.0 },
        UploadStage::Sending { sent, total } => UploadState::Sending {
            fraction: if *total == 0 {
                0.0
            } else {
                *sent as f32 / *total as f32
            },
        },
        UploadStage::Done(_) => UploadState::Done,
        UploadStage::Failed(fault) => UploadState::Failed {
            cause: match fault {
                UploadFault::Problem(problem) => words(*problem).to_owned(),
                UploadFault::Unreadable | UploadFault::Cancelled => String::new(),
            },
        },
    };
    BrowserUpload {
        id: RowRef(item.ticket.0.to_string()),
        name: item.name.clone(),
        state,
    }
}

fn read(app: &LiveApp) -> DriveRead {
    let actions = &app.drive.actions;
    if app.drive.ui.browser.listing && actions.items.is_empty() {
        return DriveRead::Loading;
    }
    match actions.faults.last().map(|f| f.problem) {
        Some(DriveProblem::Failed(
            DriveFailure::Forbidden | DriveFailure::PersonOnly | DriveFailure::SuggestOnly,
        )) if actions.items.is_empty() => DriveRead::Denied { rule: None },
        Some(problem) if actions.items.is_empty() && !app.drive.ui.browser.listing => {
            DriveRead::Failed {
                cause: words(problem).to_owned(),
            }
        },
        _ => DriveRead::Ready,
    }
}

#[must_use]
pub(crate) fn page(app: &LiveApp, width: f32) -> BrowserPage {
    let ui = &app.drive.ui.browser;
    let mut page = BrowserPage::new(read(app), width);
    page.locale = app.locale;
    page.scope = ui.scope.clone();
    page.layout = ui.layout;
    page.sort = ui.sort;
    page.filters = ui.filters.clone();
    page.filters_open = ui.filters_open;
    page.selected.clone_from(&ui.selected);
    page.menu.clone_from(&ui.menu);
    page.new_open = ui.new_open;
    page.editing = ui.editing.clone();
    let mut items: Vec<BrowserItem> = app
        .drive
        .actions
        .items
        .iter()
        .map(|d| item(app, d))
        .collect();
    items.retain(|i| picks(&ui.filters.types, i.kind.value()));
    match ui.sort {
        BrowserSort::Updated => items.sort_by_key(|i| i.modified.ago_ms),
        BrowserSort::Name => items.sort_by_key(|i| i.name.to_lowercase()),
        BrowserSort::Type => items.sort_by_key(|i| i.kind.value()),
    }
    page.items = items;
    page.uploads = app.drive.actions.uploads.items.iter().map(upload).collect();
    page
}

pub(super) fn id_of(row: &RowRef) -> Option<DocumentId> {
    DocumentId::try_new(row.0.clone()).ok()
}

pub(super) fn send(app: &mut LiveApp, request: Option<DriveRequest>) {
    if let Some(request) = request {
        app.push(Effect::DriveAction(request));
    }
}

// Why: the scope the browser shows asked for afresh, the watch's read too.
pub(crate) fn list(app: &mut LiveApp) {
    let (scope, folder) = match &app.drive.ui.browser.scope {
        BrowserScope::Shared => (DriveScope::Shared, None),
        BrowserScope::Recent => (DriveScope::Recent, None),
        BrowserScope::Folder { id, .. } => (
            DriveScope::Folder,
            DocumentFolderId::try_new(id.0.clone()).ok(),
        ),
        BrowserScope::Mine | BrowserScope::Conversation { .. } => (DriveScope::Mine, None),
    };
    app.drive.ui.browser.listing = true;
    let request = app.drive.actions.list(scope, folder);
    app.push(Effect::DriveAction(request));
}

pub(super) fn show(app: &mut LiveApp, scope: BrowserScope) {
    app.drive.ui.browser.scope = scope;
    app.drive.ui.browser.selected.clear();
    list(app);
}

fn folders(nodes: &[FolderNode], depth: u32, out: &mut Vec<FolderChoice>) {
    for node in nodes {
        out.push(FolderChoice {
            id: RowRef(node.id.to_string()),
            name: node.name.clone(),
            depth,
        });
        folders(&node.children, depth.saturating_add(1), out);
    }
}

pub(super) fn mover(app: &mut LiveApp, items: Vec<RowRef>) {
    let mut choices = Vec::new();
    if let Some(nodes) = app.drive.browse.folders.ready() {
        folders(nodes, 0, &mut choices);
    }
    app.drive.ui.browser.editing = Editing::Move {
        items,
        folders: choices,
    };
}

pub(super) fn move_to(app: &mut LiveApp, folder: &RowRef) {
    let Editing::Move { items, .. } = std::mem::take(&mut app.drive.ui.browser.editing) else {
        return;
    };
    // Why: every choice the mover offers is a folder, so a row with no folder
    // id moves nothing rather than moving to the root.
    let to = match DocumentFolderId::try_new(folder.0.clone()) {
        Ok(to) => to,
        Err(error) => {
            tracing::warn!(%error, "the chosen folder has no folder id; nothing moves");
            return;
        },
    };
    for id in items.iter().filter_map(id_of) {
        let request = app.drive.actions.move_to(&id, Some(to.clone()));
        send(app, request);
    }
}

pub(super) fn rename(app: &mut LiveApp, row: &RowRef) {
    let name = app
        .drive
        .actions
        .items
        .iter()
        .find(|i| i.id.as_str() == row.0)
        .map(|i| i.name.clone())
        .unwrap_or_default();
    let ui = &mut app.drive.ui.browser;
    ui.rename = TextEdit::new(name);
    ui.editing = Editing::Rename(row.clone());
    ui.menu = None;
}

pub(super) fn save_rename(app: &mut LiveApp) {
    let Editing::Rename(row) = std::mem::take(&mut app.drive.ui.browser.editing) else {
        return;
    };
    let name = app.drive.ui.browser.rename.text.clone();
    if let Some(id) = id_of(&row) {
        let request = app.drive.actions.rename(&id, &name);
        send(app, request);
    }
}

pub(super) fn open(app: &mut LiveApp, row: &RowRef) {
    let Some(doc) = app
        .drive
        .actions
        .items
        .iter()
        .find(|i| i.id.as_str() == row.0)
    else {
        return;
    };
    let subject = WorkSubject::Document {
        id: doc.id.to_string(),
        title: doc.name.clone(),
    };
    work::work(app, WorkIntent::Open(subject));
}

pub(super) fn copy_link(app: &mut LiveApp, row: &RowRef) {
    let (Some(id), Some(account)) = (id_of(row), app.accounts.active_account()) else {
        return;
    };
    let link = web_link(&account.url, Some(&id));
    app.push(Effect::Copy(link));
}

pub(super) fn ticket(row: &RowRef) -> Option<UploadTicket> {
    row.0.parse().ok().map(UploadTicket)
}

pub(super) fn retry_upload(app: &mut LiveApp, row: &RowRef) {
    let Some(ticket) = ticket(row) else {
        return;
    };
    let uploads = &mut app.drive.actions.uploads;
    let Some(at) = uploads.items.iter().position(|i| i.ticket == ticket) else {
        return;
    };
    let old = uploads.items.remove(at);
    for job in uploads.enqueue(&[old.path], old.folder.as_ref(), None) {
        app.push(Effect::DriveUpload(job));
    }
}

pub(super) fn each_selected(app: &mut LiveApp, act: fn(&mut LiveApp, &DocumentId)) {
    let chosen = std::mem::take(&mut app.drive.ui.browser.selected);
    for id in chosen.iter().filter_map(id_of) {
        act(app, &id);
    }
}

pub(super) fn trash(app: &mut LiveApp, id: &DocumentId) {
    let request = app.drive.actions.trash(id);
    send(app, request);
}
