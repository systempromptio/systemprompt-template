//! The Drive browser's page built from the section: the rows it shows, each
//! with its owner, access and what this person may do with it, the path to
//! the folder shown, the order, the selection, the sheet open over the list,
//! the uploads, what the last change told and the sync's figures. The page's
//! state comes from the section's own read alone.

use chrono::{DateTime, Utc};
use systemprompt_drive::view::DocumentItem;
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_sections::drive::model::{
    Access as Level, DocKind, DriveScope, Entry, EntryKind, SortKey,
};
use systemprompt_ui_sections::drive::{
    DriveProblem as Problem, DriveSheet, DriveState as Section, NameAsk, UploadStage,
};
use systemprompt_ui_sections::scheduled::InstanceFault;
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::drive::browser::{
    Access, BrowserItem, BrowserNotice, BrowserOpen, BrowserPage, BrowserScope, BrowserSort,
    BrowserUpload, DocType, Editing, Owner, Thumb, UploadState,
};
use systemprompt_ui_views::drive::{Crumb, DriveRead, When};
use systemprompt_ui_views::editor::collab::PresenceMode;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::super::super::destinations::drive_folder::{progress, sync_folder};
use super::super::super::destinations::drive_model::when;
use super::workspace::peers;

fn format_type(item: &DocumentItem) -> DocType {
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

const fn kind_type(kind: DocKind) -> DocType {
    match kind {
        DocKind::Markdown => DocType::Markdown,
        DocKind::Text | DocKind::Word => DocType::Document,
        DocKind::Slides => DocType::Slides,
        DocKind::Sheet => DocType::Sheet,
        DocKind::Pdf => DocType::Pdf,
        DocKind::Image => DocType::Image,
        DocKind::Other => DocType::Other,
    }
}

// Why: the document the actions hold names its format, which tells an HTML
// page from other text; the section's kind answers for the rest.
fn doc_type(app: &LiveApp, entry: &Entry, id: Option<&DocumentId>) -> DocType {
    match entry.kind {
        EntryKind::Folder => DocType::Folder,
        EntryKind::Document(kind) => id
            .and_then(|id| app.drive.actions.items.iter().find(|i| &i.id == id))
            .map_or_else(|| kind_type(kind), format_type),
    }
}

// Why: the owner's level is the owner's own label; each lower level is a
// quiet label of its own on the row.
const fn access_label(level: Level) -> Option<Access> {
    match level {
        Level::Share => Some(Access::Share),
        Level::Edit => Some(Access::Edit),
        Level::Comment => Some(Access::Comment),
        Level::View => Some(Access::View),
        Level::Own => None,
    }
}

fn modified(at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> When {
    at.map_or_else(
        || When {
            ago_ms: 0,
            absolute: String::new(),
        },
        |at| when(&at.to_rfc3339(), now),
    )
}

// Why: a folder carries its owner and no access level, so only its owner
// renames or moves it; a document is renamed from Edit and trashed or
// handed over only by its owner. The instance has no trash for a folder.
fn item(app: &LiveApp, entry: &Entry, now: DateTime<Utc>) -> BrowserItem {
    let id = DocumentId::try_new(entry.id.0.clone()).ok();
    let folder = entry.is_folder();
    let owner = if entry.access == Level::Own {
        Owner::Me
    } else if entry.owner.is_empty() {
        Owner::Unknown
    } else {
        Owner::Person(entry.owner.clone())
    };
    let document = id.as_ref().filter(|_| !folder);
    let ready = document.is_some_and(|id| {
        app.drive
            .actions
            .thumbnails
            .iter()
            .any(|(held, _, _)| held == id)
    });
    BrowserItem {
        id: entry.id.clone(),
        name: entry.name.clone(),
        kind: doc_type(app, entry, document),
        owner,
        access: if folder {
            None
        } else {
            access_label(entry.access)
        },
        modified: modified(entry.modified, now),
        trashed: false,
        can_edit: if folder {
            entry.access == Level::Own
        } else {
            entry.access >= Level::Edit
        },
        can_trash: !folder && entry.access == Level::Own,
        thumb: if ready { Thumb::Ready } else { Thumb::None },
        editors: document
            .map(|id| {
                peers(app, id)
                    .into_iter()
                    .filter(|p| p.state.mode == PresenceMode::Editing)
                    .map(|p| p.state.name.clone())
                    .collect()
            })
            .unwrap_or_default(),
    }
}

#[must_use]
pub(crate) fn rows(app: &LiveApp, now: DateTime<Utc>) -> Vec<BrowserItem> {
    app.drive
        .section
        .shown()
        .iter()
        .map(|entry| item(app, entry, now))
        .collect()
}

// Why: only the section's own read says how the list stands: rows not read
// yet are loading, a read refused with nothing to show is the page, and a
// refusal over rows already shown leaves them standing. A failure of any
// other change never reaches here.
fn read(s: &Section, empty: bool) -> DriveRead {
    match (s.failed, &s.entries) {
        (Some(Problem::Instance(InstanceFault::Forbidden | InstanceFault::Policy)), _) if empty => {
            DriveRead::Denied { rule: None }
        },
        (Some(problem), _) if empty => DriveRead::Failed {
            cause: problem.text(s.locale),
        },
        (_, None) => DriveRead::Loading,
        _ => DriveRead::Ready,
    }
}

fn scope(s: &Section) -> BrowserScope {
    if let Some(open) = s.trail.last() {
        return BrowserScope::Folder {
            id: open.id.clone(),
            name: open.name.clone(),
        };
    }
    match s.scope {
        DriveScope::Mine => BrowserScope::Mine,
        DriveScope::Shared => BrowserScope::Shared,
        DriveScope::Recent => BrowserScope::Recent,
    }
}

const fn sort(key: SortKey) -> BrowserSort {
    match key {
        SortKey::Modified => BrowserSort::Updated,
        SortKey::Name => BrowserSort::Name,
        SortKey::Kind => BrowserSort::Type,
    }
}

fn upload(upload: &systemprompt_ui_sections::drive::Upload, locale: Locale) -> BrowserUpload {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a share of a file's bytes, drawn as a bar"
    )]
    let fraction = if upload.total == 0 {
        0.0
    } else {
        upload.sent as f32 / upload.total as f32
    };
    let state = match upload.stage {
        UploadStage::Sending => UploadState::Sending { fraction },
        UploadStage::Done => UploadState::Done,
        UploadStage::Failed(problem) => UploadState::Failed {
            cause: problem.text(locale),
        },
        UploadStage::Cancelled => UploadState::Failed {
            cause: String::new(),
        },
    };
    BrowserUpload {
        id: RowRef(upload.ticket.number().to_string()),
        name: upload.name.clone(),
        state,
    }
}

// Why: documents moved to the trash keep the way back while any of them
// can still come back; otherwise the last change that did not hold says
// why in the section's words.
fn notice(s: &Section) -> Option<BrowserNotice> {
    if let Some(trashed) = &s.trashed {
        return Some(BrowserNotice::Trashed {
            items: trashed.ids.clone(),
            name: trashed.name.clone(),
            skipped: 0,
        });
    }
    s.notice.map(|n| BrowserNotice::Told {
        title: n.title.words().text(s.locale).to_owned(),
        cause: n.problem.text(s.locale),
    })
}

fn editing(s: &Section) -> Editing {
    match &s.sheet {
        DriveSheet::Name(form) => match &form.ask {
            NameAsk::Rename(target) => Editing::Rename(target.id().clone()),
            NameAsk::NewFolder | NameAsk::NewDocument(_) => Editing::Idle,
        },
        _ => Editing::Idle,
    }
}

fn owners(items: &[BrowserItem]) -> Vec<String> {
    let mut names: Vec<String> = items
        .iter()
        .filter_map(|i| match &i.owner {
            Owner::Person(name) => Some(name.clone()),
            Owner::Me | Owner::Unknown => None,
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

#[must_use]
pub(crate) fn page(app: &LiveApp, width: f32) -> BrowserPage {
    let s = &app.drive.section;
    let items = rows(app, Utc::now());
    let mut page = BrowserPage::new(read(s, items.is_empty()), width);
    page.locale = app.locale;
    page.scope = scope(s);
    page.layout = match s.layout {
        systemprompt_ui_sections::drive::Layout::List => {
            systemprompt_ui_views::drive::browser::BrowserLayout::List
        },
        systemprompt_ui_sections::drive::Layout::Grid => {
            systemprompt_ui_views::drive::browser::BrowserLayout::Grid
        },
    };
    page.sort = sort(s.order.key);
    page.descending = s.order.descending;
    page.filters = app.drive.ui.browser.filters.clone();
    page.open = BrowserOpen {
        filters: s.filters_open,
        sort: matches!(s.sheet, DriveSheet::Sort),
        new: matches!(s.sheet, DriveSheet::Create),
    };
    page.selected = s.selected.clone().unwrap_or_default();
    page.menu = match &s.sheet {
        DriveSheet::Menu(id) => Some(id.clone()),
        _ => None,
    };
    page.editing = editing(s);
    page.notice = notice(s);
    if let Some((_, problem)) = app.drive.ui.edit.unsaved {
        page.notice = Some(BrowserNotice::Unsaved {
            cause: problem.text(s.locale),
        });
    }
    page.owners = owners(&items);
    page.items = items;
    page.path = s
        .trail
        .iter()
        .map(|c| Crumb {
            id: c.id.clone(),
            name: c.name.clone(),
        })
        .collect();
    page.more = s.more;
    page.uploads = s.uploads.iter().map(|u| upload(u, s.locale)).collect();
    page.sync.progress = progress(&app.drive.sync);
    page.sync.folder = sync_folder(app.drive.folder, app.drive.sync.root.as_deref());
    page.sync.issues_open = app.drive.issues_open;
    page
}
