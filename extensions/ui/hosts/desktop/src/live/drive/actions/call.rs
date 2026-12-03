//! Each Drive request carried out on the applied instance's Drive client.

use systemprompt_harness::members::drive::{DriveHandle, DriveWithheld};

use super::answer::DriveAnswer;
use super::request::DriveRequest;
use super::{call_documents as docs, call_share as share};
use crate::live::destinations::drive::DriveProblem;
use crate::live::person::PersonDrive;

#[expect(
    clippy::too_many_lines,
    reason = "one match over every request, read top to bottom"
)]
pub async fn call(handle: &DriveHandle, person: &PersonDrive, request: DriveRequest) -> DriveAnswer {
    let client = if request.is_person_act() {
        person.client(handle)
    } else {
        handle.client()
    };
    let owned = client.map_err(|DriveWithheld| DriveProblem::Withheld);
    let d = owned.as_ref().map_err(|p| *p);
    match request {
        DriveRequest::List {
            generation,
            scope,
            folder,
            cursor,
        } => docs::list(d, generation, scope, folder, cursor).await,
        DriveRequest::Search {
            generation,
            text,
            scope,
        } => docs::search(d, generation, text, scope).await,
        DriveRequest::Open(id) => docs::open(d, id).await,
        DriveRequest::Rename { ticket, id, name } => docs::rename(d, ticket, id, name).await,
        DriveRequest::RenameFolder { id, name } => docs::rename_folder(d, id, name).await,
        DriveRequest::Move { ticket, id, to } => docs::move_document(d, ticket, id, to).await,
        DriveRequest::MoveFolder { id, to } => docs::move_folder(d, id, to).await,
        DriveRequest::Subfolders(parent) => docs::subfolders(d, parent).await,
        DriveRequest::CreateFolder { name, parent } => docs::create_folder(d, name, parent).await,
        DriveRequest::CreateDocument {
            name,
            template,
            folder,
        } => docs::create_document(d, name, template, folder).await,
        DriveRequest::Owners(users) => docs::owners(d, users).await,
        DriveRequest::Trash { ticket, id } => docs::trash(d, ticket, id).await,
        DriveRequest::Untrash(id) => docs::untrash(d, id).await,
        DriveRequest::Restore {
            id,
            revision,
            head,
            context,
        } => docs::restore(d, id, revision, head, context).await,
        DriveRequest::Copy {
            id,
            name,
            folder,
            context,
        } => docs::copy(d, id, name, folder, context).await,
        DriveRequest::Transfer { id, to } => docs::transfer(d, id, to).await,
        DriveRequest::PublicLinks(id) => share::public_links(d, id).await,
        DriveRequest::CreatePublicLink { id, request } => share::create_link(d, id, request).await,
        DriveRequest::RevokePublicLink { id, link } => share::revoke_link(d, id, link).await,
        DriveRequest::Invites(id) => share::invites(d, id).await,
        DriveRequest::CreateInvite { id, request } => share::create_invite(d, id, request).await,
        DriveRequest::RevokeInvite { id, invite } => share::revoke_invite(d, id, invite).await,
        DriveRequest::Grants(id) => share::grants(d, id).await,
        DriveRequest::FindPeople { query, document } => {
            share::find_people(d, query, document).await
        },
        DriveRequest::People { users, document } => share::people(d, users, document).await,
        DriveRequest::Comments(id) => share::comments(d, id).await,
        DriveRequest::Comment {
            id,
            body,
            anchor,
            context,
        } => share::comment(d, id, (body, anchor), context).await,
        DriveRequest::Share { id, user, level } => share::share(d, id, user, level).await,
        DriveRequest::Revoke { id, grant } => share::revoke(d, id, grant).await,
        DriveRequest::Reply {
            id,
            parent,
            body,
            context,
        } => share::reply(d, id, parent, body, context).await,
        DriveRequest::Resolve {
            ticket,
            id,
            comment,
        } => share::resolve(d, ticket, id, comment, false).await,
        DriveRequest::Reopen {
            ticket,
            id,
            comment,
        } => share::resolve(d, ticket, id, comment, true).await,
        DriveRequest::Thumbnail { id, size, revision } => {
            share::thumbnail(d, id, size, revision).await
        },
    }
}
