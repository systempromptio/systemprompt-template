//! The Drive's open document as its preview draws it (its body, its facts,
//! its revisions and comment threads) and the sync's figures.

use chrono::{DateTime, Utc};
use systemprompt_drive::{DriveStatus, SyncPhase};
use systemprompt_ui_views::drive::{
    DrivePreview, EntryKind, PreviewBody, RevisionLine, SyncIssue, SyncProgress,
};
use systemprompt_ui_views::transcript::RowRef;

use super::drive::{DriveState, OpenDocument, words};
use super::drive_model::{document_row, kind, listed, when};
use super::drive_threads::preview_threads;

const SYNC_PROBLEM: &str = "sync-problem";
const SYNC_NAME: &str = "Sync";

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
        facts.push((
            "Updated".to_owned(),
            when(&detail.document.updated_at, now).absolute,
        ));
    }
    let comments = match &read.threads {
        Ok(threads) => {
            let resolved = threads.iter().filter(|t| t.is_resolved()).count();
            format!(
                "{} open, {resolved} resolved",
                threads.len().saturating_sub(resolved)
            )
        },
        Err(problem) => words(*problem).to_owned(),
    };
    facts.push(("Comments".to_owned(), comments));
    facts
}

pub(super) fn preview(state: &DriveState, open: &OpenDocument, now: DateTime<Utc>) -> DrivePreview {
    let kind = listed(state)
        .iter()
        .find(|i| i.id == open.id)
        .map_or(EntryKind::Other, kind);
    let body = match open.read.as_ref().map(|r| &r.text) {
        None => PreviewBody::Loading,
        Some(Ok(text)) if text.markdown.is_empty() => PreviewBody::None,
        Some(Ok(text)) if kind == EntryKind::Markdown => PreviewBody::Markdown {
            source: text.markdown.clone(),
            truncated: text.truncated,
        },
        Some(Ok(text)) => PreviewBody::Text(text.markdown.clone()),
        Some(Err(problem)) => PreviewBody::Failed {
            cause: words(*problem).to_owned(),
        },
    };
    let revisions = open
        .read
        .as_ref()
        .and_then(|r| r.revisions.as_ref().ok())
        .map(|list| {
            list.iter()
                .map(|rev| RevisionLine {
                    id: RowRef(rev.id.to_string()),
                    label: rev
                        .message
                        .clone()
                        .unwrap_or_else(|| rev.origin_kind.clone()),
                    by: rev.actor_kind.clone(),
                    when: when(&rev.created_at, now),
                })
                .collect()
        })
        .unwrap_or_default();
    let threads = preview_threads(open.read.as_ref().map(|r| &r.threads), &state.threads, now);
    DrivePreview {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        id: document_row(&open.id),
        name: open.name.clone(),
        kind,
        body,
        facts: facts(open, now),
        revisions,
        threads,
    }
}

pub(super) fn progress(status: &DriveStatus) -> SyncProgress {
    SyncProgress {
        running: status.phase == SyncPhase::Syncing,
        items: u64::try_from(status.counts.synced).unwrap_or(u64::MAX),
        items_total: None,
        bytes: 0,
        bytes_total: None,
        conflicts: status
            .conflicts
            .iter()
            .map(|c| SyncIssue {
                id: RowRef(c.path.clone()),
                name: c.path.clone(),
                cause: format!("Kept as {}", c.sibling),
            })
            .collect(),
        failures: status
            .problem
            .iter()
            .map(|p| SyncIssue {
                id: RowRef(SYNC_PROBLEM.to_owned()),
                name: SYNC_NAME.to_owned(),
                cause: p.message.clone(),
            })
            .collect(),
    }
}
