//! The section's rows and facts read from what the instance answered: a
//! document's or a folder's entry with its owner named (and named later
//! when the name is read after the row), an opened document's facts and a
//! person found.

use chrono::{DateTime, Utc};
use systemprompt_identifiers::{DocumentFolderId, DocumentId, UserId};
use systemprompt_models::documents::client::{
    DriveDetail, DriveDocument, DriveFolder, DrivePerson,
};
use systemprompt_ui_sections::drive::model::{Access, DocKind, DriveOpened, Entry, EntryKind};
use systemprompt_ui_sections::drive::sharing::Person;

use super::row;
use crate::live::LiveApp;

pub(super) fn access(raw: Option<&str>) -> Access {
    match raw.unwrap_or_default() {
        "own" | "owner" => Access::Own,
        "share" => Access::Share,
        "edit" => Access::Edit,
        "comment" => Access::Comment,
        _ => Access::View,
    }
}

pub(super) fn when(raw: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

pub(super) fn owner(app: &LiveApp, user: &UserId) -> String {
    app.drive
        .actions
        .owner_names
        .get(user)
        .cloned()
        .flatten()
        .unwrap_or_default()
}

// Why: an owner's name is read after the listing that named the owner, so
// a row read before it is given the name once it is known.
pub(crate) fn named(app: &mut LiveApp) {
    let actions = &app.drive.actions;
    let names: Vec<(usize, String)> = app
        .drive
        .section
        .entries
        .iter()
        .flatten()
        .enumerate()
        .filter(|(_, entry)| entry.owner.is_empty())
        .filter_map(|(at, entry)| {
            let user = if entry.is_folder() {
                let id = DocumentFolderId::try_new(entry.id.0.clone()).ok()?;
                actions.find_folder(&id).map(|f| &f.owner_user_id)
            } else {
                let id = DocumentId::try_new(entry.id.0.clone()).ok()?;
                actions.owner_of(&id)
            }?;
            Some((at, actions.owner_name(user)?.to_owned()))
        })
        .collect();
    if let Some(entries) = app.drive.section.entries.as_mut() {
        for (at, name) in names {
            if let Some(entry) = entries.get_mut(at) {
                entry.owner = name;
            }
        }
    }
}

pub(super) fn document(app: &LiveApp, d: &DriveDocument) -> Entry {
    Entry {
        id: row(&d.id),
        kind: EntryKind::Document(DocKind::of(&d.format, &d.mime_type)),
        name: d.name.clone(),
        owner: owner(app, &d.owner_user_id),
        modified: when(&d.updated_at),
        size: d.size_bytes,
        access: access(d.my_access.as_deref()),
    }
}

pub(super) fn folder(app: &LiveApp, f: &DriveFolder) -> Entry {
    let mine = app.drive.actions.is_me(&f.owner_user_id);
    Entry {
        id: row(&f.id),
        kind: EntryKind::Folder,
        name: f.name.clone(),
        owner: owner(app, &f.owner_user_id),
        modified: when(&f.updated_at),
        size: None,
        access: if mine { Access::Own } else { Access::View },
    }
}

pub(super) fn opened(detail: &DriveDetail) -> DriveOpened {
    let d = &detail.document;
    DriveOpened {
        id: row(&d.id),
        name: d.name.clone(),
        kind: DocKind::of(&d.format, &d.mime_type),
        access: access(Some(&detail.my_access)),
        path: detail.folder_path.clone(),
        head: row(&d.head_revision_id),
    }
}

pub(super) fn person(p: &DrivePerson) -> Person {
    Person {
        id: row(&p.user_id),
        name: p
            .name
            .clone()
            .or_else(|| p.email.clone())
            .unwrap_or_else(|| p.user_id.to_string()),
        email: p.email.clone(),
        access: p.access.as_deref().map(|raw| access(Some(raw))),
    }
}
