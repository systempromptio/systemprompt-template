//! The Drive browser's rows built from the section: each entry shown with
//! its type, its owner, its access, when it changed, who is editing it and
//! what this person may do with it.

use chrono::{DateTime, Utc};
use systemprompt_drive::view::DocumentItem;
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_sections::drive::model::{Access as Level, DocKind, Entry, EntryKind};
use systemprompt_ui_views::drive::When;
use systemprompt_ui_views::drive::browser::{Access, BrowserItem, DocType, Owner, Thumb};
use systemprompt_ui_views::editor::collab::PresenceMode;

use super::super::super::LiveApp;
use super::super::super::destinations::drive_model::when;
use super::slots::thumb_key;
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
// gives it a new name or moves it; a document takes a new name from Edit and is
// trashed or handed over only by its owner. The instance has no trash for a
// folder.
fn item(app: &LiveApp, entry: &Entry, now: DateTime<Utc>) -> BrowserItem {
    // Why: discard-ok: a malformed entry id leaves the row without actions.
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
            || app
                .drive
                .actions
                .items
                .iter()
                .find(|i| &i.id == id)
                .is_some_and(|i| app.drive.ui.thumbs.image(&thumb_key(i)).is_some())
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
