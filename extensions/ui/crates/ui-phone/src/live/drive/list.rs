//! The listing the Drive browses, the folders a move picks from, and every
//! change made to a folder or a document: made, renamed, moved, copied,
//! uploaded, trashed and put back.

use std::sync::Arc;

use systemprompt_mobile::{DocumentList, DocumentListSnapshot, Documents, MobileError};
use systemprompt_ui_sections::drive::model::{DriveScope, Target};
use systemprompt_ui_sections::drive::{
    Asked, Capability, DriveAnswer, DriveProblem, DriveRequest, Ticket,
};
use systemprompt_ui_sections::row::RowRef;

use super::{Heard, Inner, document, documents, folder, one_folder, read};

fn browsed(inner: &Inner) -> Result<Arc<DocumentList>, MobileError> {
    let held = inner.surfaces().drive.list.clone();
    if let Some(list) = held {
        return Ok(list);
    }
    let list = documents(inner)?.list()?;
    inner.surfaces().drive.list = Some(Arc::clone(&list));
    Ok(list)
}

fn listed(snapshot: &DocumentListSnapshot) -> Vec<DriveAnswer> {
    read::failed(&snapshot.phase).map_or_else(
        || {
            vec![DriveAnswer::Listed {
                listing: read::listing(snapshot),
                extends: false,
            }]
        },
        |problem| {
            vec![DriveAnswer::Refused {
                asked: Asked::Read,
                problem,
            }]
        },
    )
}

// Why: the listing is moved only where it differs from what is asked, and
// read again where nothing does (a refresh).
pub(super) async fn read(
    inner: &Arc<Inner>,
    scope: DriveScope,
    at: Option<&RowRef>,
    query: String,
) -> Heard {
    let list = browsed(inner)?;
    let scope = Some(read::scope(scope));
    let folder = folder(at)?;
    let query = (!query.is_empty()).then_some(query);
    let held = list.state();
    let mut moved = if held.scope == scope {
        false
    } else {
        list.show(scope).await?;
        true
    };
    if list.state().folder != folder {
        list.open_folder(folder).await?;
        moved = true;
    }
    if list.state().query != query {
        list.search(query).await?;
        moved = true;
    }
    if !moved {
        list.refresh().await?;
    }
    Ok(listed(&list.state()))
}

// Why: a pull to refresh: the listing held is read again where it is.
pub(super) async fn again(inner: &Arc<Inner>) -> Heard {
    let held = inner.surfaces().drive.list.clone();
    let Some(list) = held else {
        return Ok(Vec::new());
    };
    list.refresh().await?;
    Ok(listed(&list.state()))
}

// Why: the client holds every page read so far, so the answer is the whole
// listing again.
pub(super) async fn more(inner: &Arc<Inner>) -> Heard {
    let list = browsed(inner)?;
    list.next_page().await?;
    Ok(listed(&list.state()))
}

pub(super) async fn folders(inner: &Arc<Inner>, parent: Option<RowRef>) -> Heard {
    let list = documents(inner)?.list()?;
    list.show(Some(read::scope(DriveScope::Mine))).await?;
    let at = folder(parent.as_ref())?;
    if at.is_some() {
        list.open_folder(at).await?;
    }
    let snapshot = list.state();
    if let Some(problem) = read::failed(&snapshot.phase) {
        return Ok(vec![DriveAnswer::Refused {
            asked: Asked::Folders,
            problem,
        }]);
    }
    Ok(vec![DriveAnswer::Folders {
        parent,
        folders: read::folders(&snapshot),
    }])
}

pub(super) async fn upload(
    inner: &Arc<Inner>,
    ticket: Ticket,
    (name, mime, bytes): (String, String, Vec<u8>),
    parent: Option<&RowRef>,
) -> Heard {
    let made = documents(inner)?
        .upload(name, mime, bytes, folder(parent)?)
        .await?;
    let entry = read::document(&made.document, &[]);
    Ok(vec![DriveAnswer::Uploaded {
        ticket,
        entry: Some(Box::new(entry)),
    }])
}

pub(super) async fn edit(inner: &Arc<Inner>, request: DriveRequest) -> Heard {
    let drive = documents(inner)?;
    let created = |ticket, entry| {
        vec![DriveAnswer::Created {
            ticket,
            entry: Box::new(entry),
        }]
    };
    let answers = match request {
        DriveRequest::CreateFolder {
            ticket,
            name,
            parent,
        } => {
            let made = drive.create_folder(name, folder(parent.as_ref())?).await?;
            created(ticket, read::folder(&made, &[], true))
        },
        DriveRequest::CreateDocument {
            ticket,
            name,
            parent,
            kind,
        } => {
            let Some(template) = kind.template() else {
                return Ok(vec![DriveAnswer::Refused {
                    asked: Asked::Edit(ticket),
                    problem: DriveProblem::Withheld {
                        capability: Capability::NewDocument,
                    },
                }]);
            };
            let at = folder(parent.as_ref())?;
            let made = drive.create_document(template.to_owned(), name, at).await?;
            created(ticket, read::document(&made.document, &[]))
        },
        DriveRequest::Copy {
            ticket,
            id: source,
            name,
            to,
        } => {
            let at = folder(to.as_ref())?;
            let made = drive.copy(document(&source)?, Some(name), at).await?;
            created(ticket, read::document(&made.document, &[]))
        },
        other => return keep(&drive, other).await,
    };
    Ok(answers)
}

async fn keep(drive: &Documents, request: DriveRequest) -> Heard {
    let ticket = match request {
        DriveRequest::Rename {
            ticket,
            target,
            name,
        } => {
            match target {
                // Why: discard-ok: the answer is only Kept; the folder is read again.
                Target::Document(at) => drop(drive.rename(document(&at)?, name).await?),
                Target::Folder(at) => {
                    let at = one_folder(&at)?;
                    // Why: discard-ok: the answer is only Kept; the folder is read again.
                    drop(drive.rename_folder(at, name).await?);
                },
            }
            ticket
        },
        DriveRequest::Move { ticket, target, to } => {
            let to = folder(to.as_ref())?;
            match target {
                // Why: discard-ok: the answer is only Kept; the folder is read again.
                Target::Document(at) => drop(drive.move_to(document(&at)?, to).await?),
                Target::Folder(at) => {
                    let at = one_folder(&at)?;
                    // Why: discard-ok: the answer is only Kept; the folder is read again.
                    drop(drive.move_folder(at, to).await?);
                },
            }
            ticket
        },
        DriveRequest::Trash { ticket, target } => {
            match target {
                Target::Document(at) => drive.trash(document(&at)?).await?,
                Target::Folder(at) => {
                    let at = one_folder(&at)?;
                    drive.delete_folder(at).await?;
                },
            }
            ticket
        },
        DriveRequest::Restore { ticket, id: at } => {
            // Why: discard-ok: the answer is only Kept; the folder is read again.
            drop(drive.restore(document(&at)?).await?);
            ticket
        },
        _ => return Ok(Vec::new()),
    };
    Ok(vec![DriveAnswer::Kept(ticket)])
}
