//! The inbox, the documents and the preferences.

use systemprompt_harness::client::preferences::ThemeChoice;
use systemprompt_mobile::{
    DocumentListSnapshot, DocumentSnapshot, InboxSnapshot, PreferencesSnapshot,
};

use super::words::{fault_words, phase};
use crate::clock::parse;
use crate::model::{
    CommentLine, DocRow, DocumentModel, DocumentsModel, InboxModel, InboxRow, PreferencesModel,
    ThemeWord,
};

#[must_use]
pub fn inbox(snapshot: &InboxSnapshot) -> InboxModel {
    InboxModel {
        phase: phase(&snapshot.phase),
        rows: snapshot
            .notifications
            .iter()
            .map(|notification| InboxRow {
                id: notification.id.to_string(),
                title: notification.title.clone(),
                body: notification.body.clone(),
                at: notification.last_event_at,
                unread: notification.read_at.is_none(),
            })
            .collect(),
        unread: u32::try_from(snapshot.unread.max(0)).unwrap_or(u32::MAX),
        fault: snapshot
            .action_fault
            .as_ref()
            .map(|mark| fault_words(&mark.fault)),
    }
}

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
        save_failed: snapshot.save_failed,
        signing_out: snapshot.signing_out,
    }
}
