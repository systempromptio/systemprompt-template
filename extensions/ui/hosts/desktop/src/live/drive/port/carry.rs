//! Each request of the section handed to what carries it out: a read goes
//! out through the actions and is answered by folder and page,
//! the move picker's folders are read, and every other request goes to
//! the changes, the document and sharing calls, the uploads or the
//! clipboard.

use systemprompt_models::documents::client::DriveScope as ModelScope;
use systemprompt_ui_sections::drive::model::DriveScope;
use systemprompt_ui_sections::drive::{DriveAsked, DriveRequest as Request};
use systemprompt_ui_sections::row::RowRef;

use super::super::actions::DriveRequest;
use super::super::ui::{choose_files, copy_link};
use super::edits::{copy, create, move_to, rename, restore, trash};
use super::reader::{reader, sharing};
use super::{Reading, document_id, folder_id, gone, refuse, session, share, uploads};
use crate::live::{Effect, LiveApp};

pub(super) fn push(app: &mut LiveApp, request: DriveRequest) {
    app.push(Effect::DriveAction(request));
}

// Why: the read goes out through the actions, so their listing (the open
// document's facts read from it) follows the same read; its generation is
// what an answer must carry to reach the section.
fn read(app: &mut LiveApp, scope: DriveScope, at: Option<&RowRef>, query: String) {
    let folder = at.and_then(folder_id);
    let scope = match (scope, &folder) {
        (_, Some(_)) => ModelScope::Folder,
        (DriveScope::Recent, None) => ModelScope::Recent,
        (DriveScope::Shared, None) => ModelScope::Shared,
        (DriveScope::Mine, None) => ModelScope::Mine,
    };
    let lists_folders = query.is_empty() && matches!(scope, ModelScope::Folder | ModelScope::Mine);
    let request = if query.is_empty() {
        app.drive.actions.list(scope, folder.clone())
    } else {
        let scope = if scope == ModelScope::Folder {
            ModelScope::Mine
        } else {
            scope
        };
        app.drive.actions.search(query, scope)
    };
    let generation = app.drive.actions.generation;
    session(app).reading = Some(Reading {
        generation,
        folder: folder.clone(),
        extends: false,
        documents: None,
        folders: (!lists_folders).then(Vec::new),
    });
    if lists_folders {
        push(app, DriveRequest::Subfolders(folder));
    }
    push(app, request);
}

fn more(app: &mut LiveApp) {
    let Some(request) = app.drive.actions.more() else {
        return refuse(app, DriveAsked::More, gone());
    };
    let generation = app.drive.actions.generation;
    let folder = app.drive.actions.showing.clone();
    session(app).reading = Some(Reading {
        generation,
        folder,
        extends: true,
        documents: None,
        folders: Some(Vec::new()),
    });
    push(app, request);
}

fn folders(app: &mut LiveApp, parent: Option<RowRef>) {
    let parent = match parent {
        Some(at) => match folder_id(&at) {
            Some(id) => Some(id),
            None => return refuse(app, DriveAsked::Folders, gone()),
        },
        None => None,
    };
    session(app).picking = Some(super::Picking {
        parent: parent.clone(),
    });
    push(app, DriveRequest::Subfolders(parent));
}

pub(super) fn carry(app: &mut LiveApp, request: Request) {
    match request {
        Request::Read {
            scope,
            folder,
            query,
        } => read(app, scope, folder.as_ref(), query),
        Request::More => more(app),
        Request::Folders(parent) => folders(app, parent),
        request @ (Request::CreateFolder { ticket, .. }
        | Request::CreateDocument { ticket, .. }) => {
            create(app, ticket, request);
        },
        Request::Upload { .. } => choose_files(app),
        Request::UploadFiles { parent, .. } => uploads::dropped(app, parent.as_ref()),
        Request::CancelUpload(ticket) => uploads::cancel(app, ticket),
        Request::RetryUpload(ticket) => uploads::retry(app, ticket),
        Request::Rename {
            ticket,
            target,
            name,
        } => rename(app, ticket, &target, name),
        Request::Move { ticket, target, to } => move_to(app, ticket, &target, to.as_ref()),
        Request::Trash { ticket, target } => trash(app, ticket, &target),
        Request::Copy {
            ticket,
            id,
            name,
            to,
        } => copy(app, ticket, (&id, name, to.as_ref())),
        Request::Restore { ticket, id } => restore(app, ticket, &id),
        Request::CopyLink(at) => copy_link(app, &at),
        Request::Download(at) => uploads::download(app, &at),
        Request::CopyText(text) => app.push(Effect::Copy(text)),
        Request::Access(at) => share::read(app, &at),
        Request::FindPeople { id: at, query } => {
            let document = document_id(&at);
            push(app, DriveRequest::FindPeople { query, document });
        },
        request @ (Request::Share { .. }
        | Request::Invite { .. }
        | Request::Revoke { .. }
        | Request::RevokeInvite { .. }
        | Request::CreateLink(_)
        | Request::RevokeLink { .. }
        | Request::Transfer { .. }) => sharing(app, request),
        request => reader(app, request),
    }
}
