//! The section's changes carried out through the actions: a name, a move
//! or the trash for a document (offered only while this person's access
//! allows it), the same for a folder, a folder or document made from a
//! template, a copy and a document put back from the trash.

use systemprompt_ui_sections::drive::model::Target;
use systemprompt_ui_sections::drive::{
    DriveAsked, DriveCapability, DriveProblem as Problem, DriveRequest as Request, Ticket,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::InstanceFault;

use super::super::actions::DriveRequest;
use super::carry::push;
use super::{Waited, document_id, folder_id, forbidden, gone, refuse, wait};
use crate::live::LiveApp;

fn edit(app: &mut LiveApp, ticket: Ticket, request: Option<DriveRequest>) {
    let Some(request) = request else {
        return refuse(app, DriveAsked::Edit(ticket), forbidden());
    };
    let on = match &request {
        DriveRequest::Rename { ticket: op, .. }
        | DriveRequest::Move { ticket: op, .. }
        | DriveRequest::Trash { ticket: op, .. } => Waited::Op(*op),
        DriveRequest::RenameFolder { id, .. } | DriveRequest::MoveFolder { id, .. } => {
            Waited::Folder(id.clone())
        },
        _ => return refuse(app, DriveAsked::Edit(ticket), gone()),
    };
    wait(app, on, Some(ticket));
    push(app, request);
}

pub(super) fn rename(app: &mut LiveApp, ticket: Ticket, target: &Target, name: String) {
    let request = match target {
        Target::Document(at) => document_id(at).and_then(|id| app.drive.actions.rename(&id, &name)),
        Target::Folder(at) => folder_id(at).map(|id| DriveRequest::RenameFolder { id, name }),
    };
    edit(app, ticket, request);
}

pub(super) fn move_to(app: &mut LiveApp, ticket: Ticket, target: &Target, to: Option<&RowRef>) {
    let to = to.and_then(folder_id);
    let request = match target {
        Target::Document(at) => document_id(at).and_then(|id| app.drive.actions.move_to(&id, to)),
        Target::Folder(at) => folder_id(at).map(|id| DriveRequest::MoveFolder { id, to }),
    };
    edit(app, ticket, request);
}

pub(super) fn trash(app: &mut LiveApp, ticket: Ticket, target: &Target) {
    match target {
        Target::Document(at) => {
            let request = document_id(at).and_then(|id| app.drive.actions.trash(&id));
            edit(app, ticket, request);
        },
        Target::Folder(_) => refuse(
            app,
            DriveAsked::Edit(ticket),
            Problem::Instance(InstanceFault::Policy),
        ),
    }
}

pub(super) fn create(app: &mut LiveApp, ticket: Ticket, request: Request) {
    match request {
        Request::CreateFolder { name, parent, .. } => {
            wait(app, Waited::NewFolder, Some(ticket));
            let parent = parent.as_ref().and_then(folder_id);
            push(app, DriveRequest::CreateFolder { name, parent });
        },
        Request::CreateDocument {
            name, parent, kind, ..
        } => {
            let Some(template) = kind.template() else {
                return refuse(
                    app,
                    DriveAsked::Edit(ticket),
                    Problem::Withheld {
                        capability: DriveCapability::NewDocument,
                    },
                );
            };
            wait(app, Waited::NewDocument, Some(ticket));
            let folder = parent.as_ref().and_then(folder_id);
            push(
                app,
                DriveRequest::CreateDocument {
                    name,
                    template: template.to_owned(),
                    folder,
                },
            );
        },
        _ => refuse(app, DriveAsked::Edit(ticket), gone()),
    }
}

pub(super) fn copy(
    app: &mut LiveApp,
    ticket: Ticket,
    (at, name, to): (&RowRef, String, Option<&RowRef>),
) {
    let Some(id) = document_id(at) else {
        return refuse(app, DriveAsked::Edit(ticket), gone());
    };
    wait(app, Waited::Copy(id.clone()), Some(ticket));
    let folder = to.and_then(folder_id);
    push(
        app,
        DriveRequest::Copy {
            id,
            name: Some(name),
            folder,
            context: None,
        },
    );
}

pub(super) fn restore(app: &mut LiveApp, ticket: Ticket, at: &RowRef) {
    let Some(id) = document_id(at) else {
        return refuse(app, DriveAsked::Edit(ticket), gone());
    };
    wait(app, Waited::Untrash(id.clone()), Some(ticket));
    push(app, DriveRequest::Untrash(id));
}
