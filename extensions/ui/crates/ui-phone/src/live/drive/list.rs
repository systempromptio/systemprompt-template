//! The listing the Drive browses, the folders a move picks from, and every
//! change made to a folder or a document: made, renamed, moved, copied,
//! uploaded, trashed and put back.

use std::sync::Arc;

use systemprompt_mobile::{DocumentList, DocumentListSnapshot, Documents, MobileError};
use systemprompt_ui_sections::drive::model::{DriveScope, Target};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveCapability, DriveProblem, DriveRequest, Ticket,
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
                asked: DriveAsked::Read,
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
    let scoped = list.state().scope != scope;
    if scoped {
        list.show(scope).await?;
    }
    let foldered = list.state().folder != folder;
    if foldered {
        list.open_folder(folder).await?;
    }
    let searched = list.state().query != query;
    if searched {
        list.search(query).await?;
    }
    if !(scoped || foldered || searched) {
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
            asked: DriveAsked::Folders,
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
                    asked: DriveAsked::Edit(ticket),
                    problem: DriveProblem::Withheld {
                        capability: DriveCapability::NewDocument,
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
