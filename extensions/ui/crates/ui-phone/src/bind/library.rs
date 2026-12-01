//! The inbox, the documents and the preferences.

use systemprompt_harness::client::preferences::ThemeChoice;
use systemprompt_mobile::{
    DocumentListSnapshot, DocumentSnapshot, InboxSnapshot, PreferencesSnapshot, PushState,
};

use super::words::{fault_words, phase};
use crate::clock::parse;
use crate::model::{
    CommentLine, DocRow, DocumentModel, DocumentsModel, InboxModel, InboxRow, PreferencesModel,
    PushRegistration, ThemeWord,
};

fn registration(push: &PushState) -> PushRegistration {
    match push {
        PushState::Unregistered => PushRegistration::Unregistered,
        PushState::Registering => PushRegistration::Registering,
        PushState::Registered { .. } => PushRegistration::Registered,
        PushState::Refused { .. } => PushRegistration::Failed {
            cause: "The phone gave a push token the app cannot use.".to_owned(),
        },
        PushState::Revoked => PushRegistration::Failed {
            cause: "Notifications were stopped for this phone.".to_owned(),
        },
        PushState::Failed { fault } => PushRegistration::Failed {
            cause: fault_words(fault),
        },
    }
}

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
        marking: snapshot
            .marking
            .iter()
            .flat_map(|marking| marking.ids.iter())
            .map(ToString::to_string)
            .collect(),
        push: registration(&snapshot.push),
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
