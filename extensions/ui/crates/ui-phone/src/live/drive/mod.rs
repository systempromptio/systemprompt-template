//! The Drive section's requests carried out over the client's documents.
//!
//! [`run`] takes one call, makes it, and sends what the instance answered
//! back to the UI thread as the section's own answer; a call that failed is
//! the section's refusal of what was asked, with the reason. The listing
//! the section browses and the folders a move picks from are two listings
//! of the client, so picking a destination never moves the page under it.

mod doc;
mod list;
mod share;

use std::sync::Arc;

use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_mobile::{DocumentList, DocumentView, Documents, MobileError};
use systemprompt_ui_sections::drive::{DriveAnswer, DriveAsked, DriveRequest, Ticket};
use systemprompt_ui_sections::row::RowRef;

use super::act::{id, surface};
use super::{Inner, Update};
use crate::bind::drive as read;

/// One call on the client's documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveCall {
    Ask(DriveRequest),
    // Why: an office document read as the Markdown the instance converts
    // it to, for a host with no pane to show its rendered page in.
    Converted {
        id: RowRef,
        revision: Option<RowRef>,
    },
    Upload {
        ticket: Ticket,
        name: String,
        mime: String,
        bytes: Vec<u8>,
        parent: Option<RowRef>,
    },
}

// Why: the listing browsed and the document open, kept between calls.
#[derive(Default)]
pub(crate) struct DriveSurfaces {
    list: Option<Arc<DocumentList>>,
    view: Option<Arc<DocumentView>>,
}

type Heard = Result<Vec<DriveAnswer>, MobileError>;

fn documents(inner: &Inner) -> Result<Arc<Documents>, MobileError> {
    surface(inner, |s| s.documents.as_ref())
}

fn document(at: &RowRef) -> Result<DocumentId, MobileError> {
    id(DocumentId::try_new(at.as_str()))
}

fn one_folder(at: &RowRef) -> Result<DocumentFolderId, MobileError> {
    id(DocumentFolderId::try_new(at.as_str()))
}

fn folder(at: Option<&RowRef>) -> Result<Option<DocumentFolderId>, MobileError> {
    at.map(one_folder).transpose()
}

// Why: what a request is refused as when its call fails.
const fn asked(request: &DriveRequest) -> DriveAsked {
    match request {
        DriveRequest::Read { .. } => DriveAsked::Read,
        DriveRequest::More => DriveAsked::More,
        DriveRequest::Folders(_) => DriveAsked::Folders,
        DriveRequest::CreateFolder { ticket, .. }
        | DriveRequest::CreateDocument { ticket, .. }
        | DriveRequest::Rename { ticket, .. }
        | DriveRequest::Move { ticket, .. }
        | DriveRequest::Copy { ticket, .. }
        | DriveRequest::Trash { ticket, .. }
        | DriveRequest::Restore { ticket, .. } => DriveAsked::Edit(*ticket),
        DriveRequest::Upload { .. } | DriveRequest::UploadFiles { .. } => DriveAsked::Upload(None),
        DriveRequest::RetryUpload(ticket) => DriveAsked::Upload(Some(*ticket)),
        DriveRequest::CancelUpload(ticket) => DriveAsked::UploadCancel(*ticket),
        DriveRequest::Download(_) => DriveAsked::Download,
        DriveRequest::Open(_) => DriveAsked::Open,
        DriveRequest::Body { .. } => DriveAsked::Body,
        DriveRequest::Comment { .. } => DriveAsked::Comment,
        DriveRequest::Reply { .. } => DriveAsked::Reply,
        DriveRequest::SettleComment { .. } => DriveAsked::Settle,
        DriveRequest::Revisions(_) => DriveAsked::Revisions,
        DriveRequest::RestoreRevision { .. } => DriveAsked::RestoreRevision,
        DriveRequest::Access(_) => DriveAsked::Access,
        DriveRequest::FindPeople { .. } => DriveAsked::People,
        DriveRequest::Share { .. }
        | DriveRequest::Invite { .. }
        | DriveRequest::Revoke { .. }
        | DriveRequest::RevokeInvite { .. }
        | DriveRequest::CreateLink(_)
        | DriveRequest::RevokeLink { .. }
        | DriveRequest::Transfer { .. } => DriveAsked::Share,
        DriveRequest::CopyText(_) | DriveRequest::CopyLink(_) => DriveAsked::CopyText,
    }
}

async fn ask(inner: &Arc<Inner>, request: DriveRequest) -> Heard {
    match request {
        DriveRequest::Read {
            scope,
            folder,
            query,
        } => list::read(inner, scope, folder.as_ref(), query).await,
        DriveRequest::More => list::more(inner).await,
        DriveRequest::Folders(parent) => list::folders(inner, parent).await,
        request @ (DriveRequest::CreateFolder { .. }
        | DriveRequest::CreateDocument { .. }
        | DriveRequest::Rename { .. }
        | DriveRequest::Move { .. }
        | DriveRequest::Copy { .. }
        | DriveRequest::Trash { .. }
        | DriveRequest::Restore { .. }) => list::edit(inner, request).await,
        request @ (DriveRequest::Access(_)
        | DriveRequest::FindPeople { .. }
        | DriveRequest::Share { .. }
        | DriveRequest::Invite { .. }
        | DriveRequest::Revoke { .. }
        | DriveRequest::RevokeInvite { .. }
        | DriveRequest::CreateLink(_)
        | DriveRequest::RevokeLink { .. }
        | DriveRequest::Transfer { .. }) => share::ask(inner, request).await,
        // Why: a file is picked and the clipboard written on the device;
        // neither reaches the client.
        DriveRequest::Upload { .. }
        | DriveRequest::UploadFiles { .. }
        | DriveRequest::CancelUpload(_)
        | DriveRequest::RetryUpload(_)
        | DriveRequest::CopyLink(_)
        | DriveRequest::Download(_)
        | DriveRequest::CopyText(_) => Ok(Vec::new()),
        request => doc::ask(inner, request).await,
    }
}

fn send(inner: &Inner, asked: DriveAsked, heard: Heard) {
    let answers = heard.unwrap_or_else(|error| {
        vec![DriveAnswer::Refused {
            asked,
            problem: read::problem(&error),
        }]
    });
    for answer in answers {
        inner.push(Update::Drive(Box::new(answer)));
    }
}

pub(super) async fn refresh(inner: &Arc<Inner>) -> Result<(), MobileError> {
    send(inner, DriveAsked::Read, list::again(inner).await);
    Ok(())
}

pub(super) async fn run(inner: &Arc<Inner>, call: DriveCall) -> Result<(), MobileError> {
    let (asked, heard) = match call {
        DriveCall::Ask(request) => (asked(&request), ask(inner, request).await),
        DriveCall::Converted { id, revision } => {
            (DriveAsked::Body, doc::converted(inner, id, revision).await)
        },
        DriveCall::Upload {
            ticket,
            name,
            mime,
            bytes,
            parent,
        } => (
            DriveAsked::Upload(Some(ticket)),
            list::upload(inner, ticket, (name, mime, bytes), parent.as_ref()).await,
        ),
    };
    send(inner, asked, heard);
    Ok(())
}
