//! The Drive page's rows, reduced from core's browse state: the folder tree
//! as core's `folder_rows` flattens it with the listed documents under the
//! open folder, the path, the read's state, the open document and the sync's
//! figures.

use chrono::{DateTime, Local, Utc};
use systemprompt_drive::view::DocumentItem;
use systemprompt_drive::{DriveStatus, SyncPhase};
use systemprompt_harness::client::screen::destinations::DestinationAdmission;
use systemprompt_harness::client::screen::drive::{
    DriveFailure, DriveLoad, FolderNode, folder_rows,
};
use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_ui_views::drive::{
    Crumb, DriveEntry, DrivePage, DrivePreview, DriveRead, EntryKind, EntrySync,
    PreviewBody, RevisionLine, SyncIssue, SyncProgress, When,
};
use systemprompt_ui_views::transcript::RowRef;

use super::drive::{DriveProblem, DriveState, OpenDocument, sort_of, words};
use super::drive_folder::sync_folder;
use super::drive_threads::preview_threads;

pub const ROOT: &str = "drive-root";
const ROOT_NAME: &str = "Drive";
const FOLDER: &str = "folder:";
const DOCUMENT: &str = "doc:";
const SYNC_PROBLEM: &str = "sync-problem";
const SYNC_NAME: &str = "Sync";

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

fn folder_row(id: &DocumentFolderId) -> RowRef {
    RowRef(format!("{FOLDER}{id}"))
}

fn document_row(id: &DocumentId) -> RowRef {
    RowRef(format!("{DOCUMENT}{id}"))
}

fn absolute(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local).format("%e %b %Y, %H:%M").to_string()
}

pub(super) fn when(raw: &str, now: DateTime<Utc>) -> When {
    DateTime::parse_from_rfc3339(raw).map_or_else(
        |_| When { ago_ms: 0, absolute: raw.to_owned() },
        |at| {
            let at = at.with_timezone(&Utc);
            When { ago_ms: (now - at).num_milliseconds(), absolute: absolute(at) }
        },
    )
}

fn kind(item: &DocumentItem) -> EntryKind {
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
    if status.conflicts.iter().any(|c| c.document_id.as_ref() == Some(id)) {
        return EntrySync::Conflict;
    }
    match status.phase {
        SyncPhase::Off | SyncPhase::Disabled => EntrySync::CloudOnly,
        SyncPhase::Syncing => EntrySync::Syncing,
        SyncPhase::Error => EntrySync::Failed {
            cause: status.problem.as_ref().map_or_else(String::new, |p| p.message.clone()),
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

fn listed(state: &DriveState) -> &[DocumentItem] {
    state.browse.documents.ready().map_or(state.held.as_slice(), Vec::as_slice)
}

fn entries(state: &DriveState, now: DateTime<Utc>) -> Vec<DriveEntry> {
    let tree = state.browse.folders.ready().map_or(&[][..], Vec::as_slice);
    let docs = listed(state);
    let mut out = Vec::new();
    let mut placed = false;
    for row in folder_rows(tree, &state.browse.expanded) {
        let depth = u32::try_from(row.depth).unwrap_or(u32::MAX);
        let here = state.browse.folder.as_ref() == Some(&row.id);
        out.push(DriveEntry {
            id: folder_row(&row.id),
            name: row.name.clone(),
            kind: EntryKind::Folder,
            depth,
            has_children: row.has_children || here,
            expanded: row.expanded,
            access: None,
            modified: When::default(),
            sync: EntrySync::Synced,
        });
        if here && row.expanded {
            out.extend(docs.iter().map(|d| document(d, depth.saturating_add(1), state, now)));
            placed = true;
        }
    }
    if !placed {
        out.extend(docs.iter().map(|d| document(d, 0, state, now)));
    }
    out
}

fn trail(nodes: &[FolderNode], target: &DocumentFolderId, path: &mut Vec<Crumb>) -> bool {
    for node in nodes {
        path.push(Crumb { id: folder_row(&node.id), name: node.name.clone() });
        if &node.id == target || trail(&node.children, target, path) {
            return true;
        }
        path.pop();
    }
    false
}

fn crumbs(state: &DriveState) -> Vec<Crumb> {
    let mut path = vec![Crumb { id: RowRef(ROOT.to_owned()), name: ROOT_NAME.to_owned() }];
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
        (Some(problem), _) => DriveRead::Failed { cause: words(problem).to_owned() },
        (None, DriveLoad::Ready(_)) => DriveRead::Ready,
        (None, DriveLoad::Idle | DriveLoad::Loading | DriveLoad::Failed(_)) if state.saved.is_some() => {
            DriveRead::Ready
        },
        (None, _) => DriveRead::Loading,
    }
}

fn facts(open: &OpenDocument, now: DateTime<Utc>) -> Vec<(String, String)> {
    let Some(read) = &open.read else {
        return Vec::new();
    };
    let mut facts = Vec::new();
    if let Ok(detail) = &read.detail {
        facts.push(("Access".to_owned(), detail.my_access.clone()));
        if let Some(folder) = &detail.folder_path {
            facts.push(("Folder".to_owned(), folder.clone()));
        }
        facts.push(("Updated".to_owned(), when(&detail.document.updated_at, now).absolute));
    }
    let comments = match &read.threads {
        Ok(threads) => {
            let resolved = threads.iter().filter(|t| t.is_resolved()).count();
            format!("{} open, {resolved} resolved", threads.len().saturating_sub(resolved))
        },
        Err(problem) => words(*problem).to_owned(),
    };
    facts.push(("Comments".to_owned(), comments));
    facts
}

fn preview(state: &DriveState, open: &OpenDocument, now: DateTime<Utc>) -> DrivePreview {
    let kind = listed(state).iter().find(|i| i.id == open.id).map_or(EntryKind::Other, kind);
    let body = match open.read.as_ref().map(|r| &r.text) {
        None => PreviewBody::Loading,
        Some(Ok(text)) if text.markdown.is_empty() => PreviewBody::None,
        Some(Ok(text)) if kind == EntryKind::Markdown => {
            PreviewBody::Markdown { source: text.markdown.clone(), truncated: text.truncated }
        },
        Some(Ok(text)) => PreviewBody::Text(text.markdown.clone()),
        Some(Err(problem)) => PreviewBody::Failed { cause: words(*problem).to_owned() },
    };
    let revisions = open
        .read
        .as_ref()
        .and_then(|r| r.revisions.as_ref().ok())
        .map(|list| {
            list.iter()
                .map(|rev| RevisionLine {
                    id: RowRef(rev.id.to_string()),
                    label: rev.message.clone().unwrap_or_else(|| rev.origin_kind.clone()),
                    by: rev.actor_kind.clone(),
                    when: when(&rev.created_at, now),
                })
                .collect()
        })
        .unwrap_or_default();
    let threads = preview_threads(open.read.as_ref().map(|r| &r.threads), &state.threads, now);
    DrivePreview { id: document_row(&open.id), name: open.name.clone(), kind, body, facts: facts(open, now), revisions, threads }
}

fn progress(status: &DriveStatus) -> SyncProgress {
    SyncProgress {
        running: status.phase == SyncPhase::Syncing,
        items: u64::try_from(status.counts.synced).unwrap_or(u64::MAX),
        items_total: None,
        bytes: 0,
        bytes_total: None,
        conflicts: status
            .conflicts
            .iter()
            .map(|c| SyncIssue { id: RowRef(c.path.clone()), name: c.path.clone(), cause: format!("Kept as {}", c.sibling) })
            .collect(),
        failures: status
            .problem
            .iter()
            .map(|p| SyncIssue { id: RowRef(SYNC_PROBLEM.to_owned()), name: SYNC_NAME.to_owned(), cause: p.message.clone() })
            .collect(),
    }
}

#[must_use]
pub fn build(state: &DriveState, admission: DestinationAdmission, now: DateTime<Utc>) -> DrivePage {
    DrivePage {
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
