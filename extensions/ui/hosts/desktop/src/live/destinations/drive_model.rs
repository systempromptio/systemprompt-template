//! The Drive page's rows, reduced from core's browse state: the folder tree as
//! core's `folder_rows` flattens it with the listed documents under the open
//! folder, the path and the read's state;
//!
//! the open document and the sync's figures are `drive_preview`'s.

use chrono::{DateTime, Local, Utc};
use systemprompt_drive::view::DocumentItem;
use systemprompt_drive::{DriveStatus, SyncPhase};
use systemprompt_harness::client::screen::destinations::DestinationAdmission;
use systemprompt_harness::client::screen::drive::{
    DriveFailure, DriveLoad, FolderNode, folder_rows,
};
use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_ui_views::drive::{
    Crumb, DriveEntry, DrivePage, DriveRead, EntryKind, EntrySync, When,
};
use systemprompt_ui_views::transcript::RowRef;

use super::drive::{DriveProblem, DriveState, sort_of, words};
use super::drive_folder::sync_folder;
use super::drive_preview::{preview, progress};

pub const ROOT: &str = "drive-root";
const ROOT_NAME: &str = "Drive";
const FOLDER: &str = "folder:";
const DOCUMENT: &str = "doc:";

/// What a row of the page stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picked<'a> {
    Root,
    Folder(&'a str),
    Document(&'a str),
}

#[must_use]
pub fn picked(row: &RowRef) -> Option<Picked<'_>> {
    if row.0 == ROOT {
        return Some(Picked::Root);
    }
    row.0
        .strip_prefix(FOLDER)
        .map(Picked::Folder)
        .or_else(|| row.0.strip_prefix(DOCUMENT).map(Picked::Document))
}

pub(crate) fn folder_row(id: &DocumentFolderId) -> RowRef {
    RowRef(format!("{FOLDER}{id}"))
}

pub(super) fn document_row(id: &DocumentId) -> RowRef {
    RowRef(format!("{DOCUMENT}{id}"))
}

fn absolute(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local)
        .format("%e %b %Y, %H:%M")
        .to_string()
}

pub(crate) fn when(raw: &str, now: DateTime<Utc>) -> When {
    DateTime::parse_from_rfc3339(raw).map_or_else(
        |_| When {
            ago_ms: 0,
            absolute: raw.to_owned(),
        },
        |at| {
            let at = at.with_timezone(&Utc);
            When {
                ago_ms: (now - at).num_milliseconds(),
                absolute: absolute(at),
            }
        },
    )
}

pub(super) fn kind(item: &DocumentItem) -> EntryKind {
    let mime = item.mime_type.as_str();
    if item.format == "markdown" || mime == "text/markdown" {
        EntryKind::Markdown
    } else if mime.starts_with("image/") {
        EntryKind::Image
    } else if mime == "text/plain" || item.format == "text" {
        EntryKind::Text
    } else if mime.starts_with("text/") || mime == "application/json" {
        EntryKind::Code
    } else {
        EntryKind::Other
    }
}

fn entry_sync(status: &DriveStatus, id: &DocumentId) -> EntrySync {
    if status
        .conflicts
        .iter()
        .any(|c| c.document_id.as_ref() == Some(id))
    {
        return EntrySync::Conflict;
    }
    match status.phase {
        SyncPhase::Off | SyncPhase::Disabled => EntrySync::CloudOnly,
        SyncPhase::Syncing => EntrySync::Syncing,
        SyncPhase::Error => EntrySync::Failed {
            cause: status
                .problem
                .as_ref()
                .map_or_else(String::new, |p| p.message.clone()),
        },
        SyncPhase::Idle | SyncPhase::Paused => EntrySync::Synced,
    }
}

fn document(item: &DocumentItem, depth: u32, state: &DriveState, now: DateTime<Utc>) -> DriveEntry {
    DriveEntry {
        id: document_row(&item.id),
        name: item.name.clone(),
        kind: kind(item),
        depth,
        has_children: false,
        expanded: false,
        access: item.my_access.clone(),
        modified: when(&item.updated_at, now),
        sync: entry_sync(&state.sync, &item.id),
    }
}

pub(super) fn listed(state: &DriveState) -> &[DocumentItem] {
    state
        .browse
        .documents
        .ready()
        .map_or(state.held.as_slice(), Vec::as_slice)
}

fn known(nodes: &[FolderNode], id: &DocumentFolderId) -> bool {
    nodes.iter().any(|n| &n.id == id || known(&n.children, id))
}

// Why: the folder a listed document is drawn under: its own folder when the
// tree holds it, else the open folder its listing was read for; `None` is
// the Drive's root. A search lists its matches flat at the root.
fn home<'a>(
    state: &'a DriveState,
    tree: &[FolderNode],
    item: &'a DocumentItem,
) -> Option<&'a DocumentFolderId> {
    if searching(state) {
        return None;
    }
    item.folder_id
        .as_ref()
        .filter(|id| known(tree, id))
        .or(state.browse.folder.as_ref())
}

fn searching(state: &DriveState) -> bool {
    !state.browse.query.trim().is_empty()
}

// Why: a folder's documents from the listing when it holds them, else from
// the folder's own level read, so every open folder shows its documents
// whichever one the listing was read for.
fn inside<'a>(
    state: &'a DriveState,
    tree: &[FolderNode],
    folder: &DocumentFolderId,
) -> Vec<&'a DocumentItem> {
    let read: Vec<&DocumentItem> = listed(state)
        .iter()
        .filter(|d| home(state, tree, d) == Some(folder))
        .collect();
    if !read.is_empty() || searching(state) {
        return read;
    }
    state.levels.documents_in(folder).iter().collect()
}

// Why: folders first, each open one with its documents under it, then the
// documents at the root; a document in a shut folder is not drawn, nor one
// whose folder the tree has not read yet. A folder not yet read may hold
// more, so it can open.
fn entries(state: &DriveState, now: DateTime<Utc>) -> Vec<DriveEntry> {
    let tree = state.browse.folders.ready().map_or(&[][..], Vec::as_slice);
    let docs = listed(state);
    let mut out = Vec::new();
    for row in folder_rows(tree, &state.browse.expanded) {
        let depth = u32::try_from(row.depth).unwrap_or(u32::MAX);
        let inside = inside(state, tree, &row.id);
        let holds = !inside.is_empty() || !state.levels.loaded(&row.id);
        out.push(DriveEntry {
            id: folder_row(&row.id),
            name: row.name.clone(),
            kind: EntryKind::Folder,
            depth,
            has_children: row.has_children || holds,
            expanded: row.expanded,
            access: None,
            modified: When::default(),
            sync: EntrySync::Synced,
        });
        if row.expanded {
            out.extend(
                inside
                    .into_iter()
                    .map(|d| document(d, depth.saturating_add(1), state, now)),
            );
        }
    }
    out.extend(
        docs.iter()
            .filter(|d| home(state, tree, d).is_none())
            .filter(|d| d.folder_id.is_none() || searching(state))
            .map(|d| document(d, 0, state, now)),
    );
    out
}

fn trail(nodes: &[FolderNode], target: &DocumentFolderId, path: &mut Vec<Crumb>) -> bool {
    for node in nodes {
        path.push(Crumb {
            id: folder_row(&node.id),
            name: node.name.clone(),
        });
        if &node.id == target || trail(&node.children, target, path) {
            return true;
        }
        path.pop();
    }
    false
}

fn crumbs(state: &DriveState) -> Vec<Crumb> {
    let mut path = vec![Crumb {
        id: RowRef(ROOT.to_owned()),
        name: ROOT_NAME.to_owned(),
    }];
    if let (Some(target), Some(tree)) = (&state.browse.folder, state.browse.folders.ready()) {
        trail(tree, target, &mut path);
    }
    path
}

fn read(state: &DriveState) -> DriveRead {
    match (state.problem, &state.browse.documents) {
        (Some(DriveProblem::Failed(DriveFailure::Unreachable)), _) => DriveRead::Offline {
            saved: state.saved.map(absolute),
        },
        (Some(DriveProblem::Failed(DriveFailure::Forbidden | DriveFailure::PersonOnly)), _) => {
            DriveRead::Denied { rule: None }
        },
        (Some(problem), _) => DriveRead::Failed {
            cause: words(problem).to_owned(),
        },
        (None, DriveLoad::Ready(_)) => DriveRead::Ready,
        (None, DriveLoad::Idle | DriveLoad::Loading | DriveLoad::Failed(_))
            if state.saved.is_some() =>
        {
            DriveRead::Ready
        },
        (None, _) => DriveRead::Loading,
    }
}

#[must_use]
pub fn build(state: &DriveState, admission: DestinationAdmission, now: DateTime<Utc>) -> DrivePage {
    DrivePage {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        admission,
        read: read(state),
        path: crumbs(state),
        entries: entries(state, now),
        version: state.version,
        selected: state.browse.selected.as_ref().map(document_row),
        sort: sort_of(state.browse.sort),
        searching: !state.browse.query.trim().is_empty(),
        more: state.browse.next_cursor.is_some(),
        sync: progress(&state.sync),
        issues_open: state.issues_open,
        preview: state.open.as_ref().map(|open| preview(state, open, now)),
        folder: sync_folder(state.folder, state.sync.root.as_deref()),
        ask: false,
    }
}
