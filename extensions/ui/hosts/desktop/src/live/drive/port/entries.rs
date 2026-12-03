//! The section's rows and facts read from what the instance answered: a
//! document's or a folder's entry with its owner named, an opened
//! document's facts and a person found.

use chrono::{DateTime, Utc};
use systemprompt_identifiers::UserId;
use systemprompt_models::documents::client::{DriveDetail, DriveDocument, DriveFolder, DrivePerson};
use systemprompt_ui_sections::drive::model::{Access, DocKind, Entry, EntryKind, Opened};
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

pub(super) fn opened(detail: &DriveDetail) -> Opened {
    let d = &detail.document;
    Opened {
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
