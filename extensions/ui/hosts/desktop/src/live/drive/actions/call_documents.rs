//! The listing and lifecycle requests carried out on the Drive client.

use systemprompt_drive::ListQuery;
use systemprompt_identifiers::{
    ContextId, DocumentFolderId, DocumentId, DocumentRevisionId, UserId,
};
use systemprompt_models::documents::client::{
    CreateDocumentRequest, CreateFolderRequest, DriveListing, DriveScope,
};

use super::answer::DriveAnswer;
use super::call_share::{Client, fail};
use super::optimism::OpTicket;
use crate::live::destinations::drive::DriveProblem;

// Why: the folder's documents and the scope's search answer as one listing
// read; only the query differs.
async fn listed(drive: Client<'_>, query: ListQuery) -> Result<DriveListing, DriveProblem> {
    drive?.list_documents(&query).await.map_err(|e| fail(&e))
}

pub(super) async fn list(
    drive: Client<'_>,
    generation: u64,
    scope: DriveScope,
    folder: Option<DocumentFolderId>,
    cursor: Option<String>,
) -> DriveAnswer {
    let query = ListQuery {
        scope,
        folder,
        cursor,
        ..ListQuery::default()
    };
    DriveAnswer::Listed {
        generation,
        result: listed(drive, query).await,
    }
}

pub(super) async fn search(
    drive: Client<'_>,
    generation: u64,
    text: String,
    scope: DriveScope,
) -> DriveAnswer {
    let query = ListQuery {
        scope,
        query: Some(text),
        ..ListQuery::default()
    };
    DriveAnswer::Searched {
        generation,
        result: listed(drive, query).await,
    }
}

pub(super) async fn open(drive: Client<'_>, id: DocumentId) -> DriveAnswer {
    let result = async {
        drive?
            .document(&id)
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Opened { id, result }
}

pub(super) async fn rename(
    drive: Client<'_>,
    ticket: OpTicket,
    id: DocumentId,
    name: String,
) -> DriveAnswer {
    let result = async {
        drive?
            .rename(&id, &name)
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Renamed { ticket, id, result }
}

pub(super) async fn rename_folder(
    drive: Client<'_>,
    id: DocumentFolderId,
    name: String,
) -> DriveAnswer {
    let result = async { drive?.rename_folder(&id, &name).await.map_err(|e| fail(&e)) }.await;
    DriveAnswer::FolderRenamed { id, result }
}

pub(super) async fn subfolders(drive: Client<'_>, parent: Option<DocumentFolderId>) -> DriveAnswer {
    let result = async { drive?.folders(parent.as_ref()).await.map_err(|e| fail(&e)) }.await;
    DriveAnswer::Subfolders { parent, result }
}

pub(super) async fn create_folder(
    drive: Client<'_>,
    name: String,
    parent: Option<DocumentFolderId>,
) -> DriveAnswer {
    let request = CreateFolderRequest {
        name,
        parent_id: parent,
    };
    let result = async { drive?.create_folder(&request).await.map_err(|e| fail(&e)) }.await;
    DriveAnswer::FolderCreated { result }
}

pub(super) async fn create_document(
    drive: Client<'_>,
    name: String,
    template_id: String,
    folder: Option<DocumentFolderId>,
) -> DriveAnswer {
    let request = CreateDocumentRequest {
        template_id,
        name,
        folder_id: folder,
    };
    let result = async {
        drive?
            .create_document(&request, None)
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::DocumentCreated { result }
}

pub(super) async fn owners(drive: Client<'_>, users: Vec<UserId>) -> DriveAnswer {
    let result = async { drive?.people(&users, None).await.map_err(|e| fail(&e)) }.await;
    DriveAnswer::OwnersNamed { result }
}

pub(super) async fn move_document(
    drive: Client<'_>,
    ticket: OpTicket,
    id: DocumentId,
    to: Option<DocumentFolderId>,
) -> DriveAnswer {
    let result = async {
        drive?
            .move_document(&id, to.as_ref())
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Moved { ticket, id, result }
}

pub(super) async fn move_folder(
    drive: Client<'_>,
    id: DocumentFolderId,
    to: Option<DocumentFolderId>,
) -> DriveAnswer {
    let result = async {
        drive?
            .move_folder(&id, to.as_ref())
            .await
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::FolderMoved { id, result }
}

pub(super) async fn trash(drive: Client<'_>, ticket: OpTicket, id: DocumentId) -> DriveAnswer {
    let result = async { drive?.trash(&id).await.map_err(|e| fail(&e)) }.await;
    DriveAnswer::Trashed { ticket, id, result }
}

pub(super) async fn untrash(drive: Client<'_>, id: DocumentId) -> DriveAnswer {
    let result = async {
        drive?
            .untrash(&id)
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Untrashed { id, result }
}

pub(super) async fn restore(
    drive: Client<'_>,
    id: DocumentId,
    revision: DocumentRevisionId,
    head: Option<DocumentRevisionId>,
    context: Option<ContextId>,
) -> DriveAnswer {
    let result = async {
        drive?
            .restore(&id, &revision, head.as_ref(), context.as_ref())
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Restored { id, result }
}

pub(super) async fn copy(
    drive: Client<'_>,
    id: DocumentId,
    name: Option<String>,
    folder: Option<DocumentFolderId>,
    context: Option<ContextId>,
) -> DriveAnswer {
    let result = async {
        drive?
            .copy(&id, name.as_deref(), folder.as_ref(), context.as_ref())
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Copied { id, result }
}

pub(super) async fn transfer(drive: Client<'_>, id: DocumentId, to: UserId) -> DriveAnswer {
    let result = async {
        drive?
            .transfer(&id, &to)
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Transferred { id, result }
}
