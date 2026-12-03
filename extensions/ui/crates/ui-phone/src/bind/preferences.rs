//! The documents and the preferences.

use systemprompt_harness::client::preferences::ThemeChoice;
use systemprompt_mobile::{DocumentListSnapshot, DocumentSnapshot, PreferencesSnapshot};

use super::words::{fault_words, phase};
use crate::clock::parse;
use crate::model::{
    CommentLine, DocRow, DocumentModel, DocumentsModel, PreferencesModel, ThemeWord,
};

#[must_use]
pub fn documents(snapshot: &DocumentListSnapshot) -> DocumentsModel {
    let folders = snapshot.folders.iter().map(|folder| DocRow {
        id: folder.id.to_string(),
        name: folder.name.clone(),
        folder: true,
        updated_at: parse(&folder.updated_at),
    });
    let documents = snapshot.documents.iter().map(|document| DocRow {
        id: document.id.to_string(),
        name: document.name.clone(),
        folder: false,
        updated_at: parse(&document.updated_at),
    });
    DocumentsModel {
        phase: phase(&snapshot.phase),
        rows: folders.chain(documents).collect(),
        folder: snapshot.folder.as_ref().map(ToString::to_string),
        more: snapshot.has_next_page,
    }
}

#[must_use]
pub fn document(snapshot: &DocumentSnapshot) -> DocumentModel {
    DocumentModel {
        id: snapshot.id.to_string(),
        phase: phase(&snapshot.phase),
        name: snapshot
            .detail
            .as_ref()
            .map_or_else(String::new, |detail| detail.document.name.clone()),
        path: snapshot
            .detail
            .as_ref()
            .and_then(|detail| detail.folder_path.clone()),
        body: snapshot.body.as_ref().map_or_else(Vec::new, |body| {
            body.nodes
                .iter()
                .map(|node| node.text.trim().to_owned())
                .filter(|text| !text.is_empty())
                .collect()
        }),
        body_fault: snapshot.body_fault.as_ref().map(fault_words),
        comments: snapshot
            .comments
            .iter()
            .map(|comment| CommentLine {
                id: comment.id.to_string(),
                author: comment.author_user_id.to_string(),
                body: comment.body.clone(),
                at: parse(&comment.created_at),
                resolved: comment.resolved_at.is_some(),
            })
            .collect(),
        commenting: snapshot.commenting,
        fault: snapshot.comment_fault.as_ref().map(fault_words),
        settling: snapshot
            .settling
            .iter()
            .map(|change| change.comment_id.to_string())
            .collect(),
        settle_fault: snapshot
            .settle_fault
            .as_ref()
            .map(|failed| fault_words(&failed.fault)),
    }
}

#[must_use]
pub fn preferences(snapshot: &PreferencesSnapshot) -> PreferencesModel {
    PreferencesModel {
        phase: phase(&snapshot.phase),
        theme: match snapshot.settings.theme {
            ThemeChoice::System => ThemeWord::System,
            ThemeChoice::Light => ThemeWord::Light,
            ThemeChoice::Dark => ThemeWord::Dark,
        },
        notifications: snapshot.settings.notifications,
        instance: snapshot.support.instance.clone(),
        version: snapshot.support.harness_version.clone(),
        build: snapshot.support.build.clone(),
        core_version: snapshot.support.core_version.clone(),
        save_failed: snapshot.save_failed,
        signing_out: snapshot.signing_out,
    }
}
