//! The Drive browser's page built from the actions' listing and folders: each
//! row with its owner, access and what this person may do with it, the path
//! to the open folder, the sync's figures and what the last change told.

use chrono::{DateTime, Utc};
use systemprompt_drive::view::DocumentItem;
use systemprompt_harness::client::screen::drive::DriveFailure;
use systemprompt_models::documents::AccessLevel;
use systemprompt_models::documents::client::DriveFolder;
use systemprompt_ui_views::drive::browser::{
    Access, BrowserItem, BrowserOpen, BrowserPage, BrowserScope, BrowserSort, BrowserUpload,
    DocType, Owner, Thumb, UploadState,
};
use systemprompt_ui_views::drive::{Crumb, DriveRead};
use systemprompt_ui_views::editor::collab::PresenceMode;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::super::super::destinations::drive::{DriveProblem, words};
use super::super::super::destinations::drive_folder::sync_folder;
use super::super::super::destinations::drive_model::{folder_row, when};
use super::super::super::destinations::drive_preview::progress;
use super::super::actions::{DriveAbility, DriveActions, UploadFault, UploadStage};
use super::browser_nav::{folder_of, searching};
use super::picks;
use super::workspace::peers;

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

// Why: the owner's level is the owner's own label; each lower level is a
// quiet label of its own on the row.
const fn access_label(level: Option<AccessLevel>) -> Option<Access> {
    match level {
        Some(AccessLevel::Share) => Some(Access::Share),
        Some(AccessLevel::Edit) => Some(Access::Edit),
        Some(AccessLevel::Comment) => Some(Access::Comment),
        Some(AccessLevel::View) => Some(Access::View),
        Some(AccessLevel::Own) | None => None,
    }
}

// Why: an owner is you, a name read for the owner, or unknown until the
// name has been read; it is never the access level.
fn owner_of(actions: &DriveActions, owner: Option<&systemprompt_identifiers::UserId>) -> Owner {
    match owner {
        Some(user) if actions.is_me(user) => Owner::Me,
        Some(user) => actions
            .owner_name(user)
            .map_or(Owner::Unknown, |name| Owner::Person(name.to_owned())),
        None => Owner::Unknown,
    }
}

fn item(app: &LiveApp, doc: &DocumentItem, now: DateTime<Utc>) -> BrowserItem {
    let actions = &app.drive.actions;
    let abilities = actions.abilities(&doc.id);
    let owner = if abilities.level == Some(AccessLevel::Own) {
        Owner::Me
    } else {
        owner_of(actions, actions.owner_of(&doc.id))
    };
    let ready = actions.thumbnails.iter().any(|(id, _, _)| id == &doc.id);
    BrowserItem {
        id: RowRef(doc.id.to_string()),
        name: doc.name.clone(),
        kind: doc_type(doc),
        owner,
        access: access_label(abilities.level),
        modified: when(&doc.updated_at, now),
        trashed: false,
        can_edit: abilities.allows(DriveAbility::Rename),
        can_trash: abilities.allows(DriveAbility::Trash),
        thumb: if ready { Thumb::Ready } else { Thumb::None },
        editors: peers(app, &doc.id)
            .into_iter()
            .filter(|p| p.state.mode == PresenceMode::Editing)
            .map(|p| p.state.name.clone())
            .collect(),
    }
}

// Why: a folder carries its owner and no access level, so only its owner
// renames or moves it; the instance refuses anyone else.
fn folder_item(app: &LiveApp, folder: &DriveFolder, now: DateTime<Utc>) -> BrowserItem {
    let actions = &app.drive.actions;
    let owner = owner_of(actions, Some(&folder.owner_user_id));
    BrowserItem {
        id: folder_row(&folder.id),
        name: folder.name.clone(),
        kind: DocType::Folder,
        can_edit: owner == Owner::Me,
        owner,
        access: None,
        modified: when(&folder.updated_at, now),
        trashed: false,
        can_trash: false,
        thumb: Thumb::None,
        editors: Vec::new(),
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

// Why: "empty" is about the rows the scope shows, not the folders cached from
// every level read so far, so Shared and Recent load and are refused on
// their own.
fn read(app: &LiveApp, empty: bool) -> DriveRead {
    let actions = &app.drive.actions;
    if app.drive.ui.browser.listing && empty {
        return DriveRead::Loading;
    }
    match actions.faults.last().map(|f| f.problem) {
        Some(DriveProblem::Failed(
            DriveFailure::Forbidden | DriveFailure::PersonOnly | DriveFailure::SuggestOnly,
        )) if empty => DriveRead::Denied { rule: None },
        Some(problem) if empty && !app.drive.ui.browser.listing => DriveRead::Failed {
            cause: words(problem).to_owned(),
        },
        _ => DriveRead::Ready,
    }
}

// Why: Mine lists a person's documents at the Drive's root and their
// folders beside them; a search lists its matches flat, folders left out.
pub(crate) fn rows(app: &LiveApp, now: DateTime<Utc>) -> Vec<BrowserItem> {
    let ui = &app.drive.ui.browser;
    let actions = &app.drive.actions;
    let finding = searching(app);
    let level = match &ui.scope {
        BrowserScope::Mine => Some(None),
        BrowserScope::Folder { id, .. } => folder_of(id).map(Some),
        _ => None,
    };
    let mut folders: Vec<BrowserItem> = level
        .filter(|_| !finding)
        .map(|parent| actions.folders_under(parent.as_ref()))
        .unwrap_or_default()
        .iter()
        .map(|f| folder_item(app, f, now))
        .collect();
    let at_root = ui.scope == BrowserScope::Mine && !finding;
    let mut docs: Vec<BrowserItem> = actions
        .items
        .iter()
        .filter(|d| !at_root || d.folder_id.is_none())
        .map(|d| item(app, d, now))
        .collect();
    for group in [&mut folders, &mut docs] {
        group.retain(|i| picks(&ui.filters.types, i.kind.value()));
        match ui.sort {
            BrowserSort::Updated => group.sort_by_key(|i| i.modified.ago_ms),
            BrowserSort::Name => group.sort_by_key(|i| i.name.to_lowercase()),
            BrowserSort::Type => group.sort_by_key(|i| i.kind.value()),
        }
    }
    folders.append(&mut docs);
    folders
}

fn path(app: &LiveApp) -> Vec<Crumb> {
    let BrowserScope::Folder { id, .. } = &app.drive.ui.browser.scope else {
        return Vec::new();
    };
    let Some(open) = folder_of(id) else {
        return Vec::new();
    };
    app.drive
        .actions
        .folder_path(&open)
        .into_iter()
        .map(|f| Crumb {
            id: folder_row(&f.id),
            name: f.name.clone(),
        })
        .collect()
}

#[must_use]
pub(crate) fn page(app: &LiveApp, width: f32) -> BrowserPage {
    let ui = &app.drive.ui.browser;
    let items = rows(app, Utc::now());
    let mut page = BrowserPage::new(read(app, items.is_empty()), width);
    page.locale = app.locale;
    page.scope = ui.scope.clone();
    page.layout = ui.layout;
    page.sort = ui.sort;
    page.filters = ui.filters.clone();
    page.open = BrowserOpen {
        filters: ui.filters_open,
        sort: ui.sort_open,
        new: ui.new_open,
    };
    page.selected.clone_from(&ui.selected);
    page.menu.clone_from(&ui.menu);
    page.editing = ui.editing.clone();
    page.notice.clone_from(&ui.notice);
    page.items = items;
    page.path = path(app);
    page.more = app.drive.actions.cursor.is_some();
    page.uploads = app.drive.actions.uploads.items.iter().map(upload).collect();
    page.sync.progress = progress(&app.drive.sync);
    page.sync.folder = sync_folder(app.drive.folder, app.drive.sync.root.as_deref());
    page.sync.issues_open = app.drive.issues_open;
    page
}
