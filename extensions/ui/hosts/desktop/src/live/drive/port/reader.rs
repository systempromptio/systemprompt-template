//! The section's requests about one document carried out through the
//! actions: it opened with its body and revisions, a comment or a reply
//! sent, a comment settled, a revision restored, and each change to who
//! reaches it.

use systemprompt_drive::client::{InviteRequest, PublicLinkRequest};
use systemprompt_identifiers::{
    DocumentCommentId, DocumentInviteId, DocumentRevisionId, PublicLinkId, UserId,
};
use systemprompt_models::documents::access::AccessLevel;
use systemprompt_ui_sections::drive::model::Access;
use systemprompt_ui_sections::drive::{DriveAsked, DriveRequest as Request};
use systemprompt_ui_sections::row::RowRef;

use super::super::actions::DriveRequest;
use super::carry::push;
use super::{Waited, document, document_id, forbidden, gone, refuse, wait};
use crate::live::LiveApp;

const fn level(level: Access) -> AccessLevel {
    match level {
        Access::View => AccessLevel::View,
        Access::Comment => AccessLevel::Comment,
        Access::Edit => AccessLevel::Edit,
        Access::Share => AccessLevel::Share,
        Access::Own => AccessLevel::Own,
    }
}

const fn level_key(access: Access) -> &'static str {
    match access {
        Access::View => "view",
        Access::Comment => "comment",
        Access::Edit => "edit",
        Access::Share => "share",
        Access::Own => "owner",
    }
}

fn shared(
    app: &mut LiveApp,
    at: &RowRef,
    request: impl FnOnce(&mut LiveApp) -> Option<DriveRequest>,
) {
    let Some(id) = document_id(at) else {
        return refuse(app, DriveAsked::Share, gone());
    };
    match request(app) {
        Some(request) => {
            wait(app, Waited::Share(id), None);
            push(app, request);
        },
        None => refuse(app, DriveAsked::Share, forbidden()),
    }
}

pub(super) fn sharing(app: &mut LiveApp, request: Request) {
    let at = match &request {
        Request::Share { id, .. }
        | Request::Invite { id, .. }
        | Request::Revoke { id, .. }
        | Request::RevokeInvite { id, .. }
        | Request::CreateLink(id)
        | Request::RevokeLink { id, .. }
        | Request::Transfer { id, .. } => id.clone(),
        _ => return,
    };
    let Some(id) = document_id(&at) else {
        return refuse(app, DriveAsked::Share, gone());
    };
    shared(app, &at, move |app| match request {
        Request::Share {
            person, level: to, ..
        } => Some(DriveRequest::Share {
            id,
            user: UserId::try_new(person.0).ok()?,
            level: level_key(to).to_owned(),
        }),
        Request::Invite {
            email, level: to, ..
        } => Some(DriveRequest::CreateInvite {
            id,
            request: InviteRequest {
                email,
                level: level(to),
                days: None,
            },
        }),
        Request::Revoke { grant, .. } => Some(DriveRequest::Revoke { id, grant: grant.0 }),
        Request::RevokeInvite { invite, .. } => Some(DriveRequest::RevokeInvite {
            id,
            invite: DocumentInviteId::try_new(invite.0).ok()?,
        }),
        Request::CreateLink(_) => Some(DriveRequest::CreatePublicLink {
            id,
            request: PublicLinkRequest {
                password: None,
                days: None,
            },
        }),
        Request::RevokeLink { link, .. } => Some(DriveRequest::RevokePublicLink {
            id,
            link: PublicLinkId::try_new(link.0).ok()?,
        }),
        Request::Transfer { to, .. } => {
            let to = UserId::try_new(to.0).ok()?;
            app.drive.actions.transfer(&id, to)
        },
        _ => None,
    });
}

pub(super) fn reader(app: &mut LiveApp, request: Request) {
    match request {
        Request::Open(at) => document::opened(app, &at),
        Request::Comment {
            id: at,
            body,
            anchor,
        } => document::send_comment(app, &at, body, anchor),
        Request::Reply {
            id: at,
            parent,
            body,
        } => document::send_reply(app, &at, &parent, body),
        Request::SettleComment {
            id: at,
            comment,
            reopen,
        } => {
            let id = document_id(&at);
            // Why: discard-ok: a malformed comment id refuses as gone.
            let comment = DocumentCommentId::try_new(comment.0).ok();
            let request = id
                .zip(comment)
                .and_then(|(id, comment)| app.drive.actions.resolve(&id, &comment, reopen));
            match request {
                Some(
                    request @ (DriveRequest::Resolve { ticket, .. }
                    | DriveRequest::Reopen { ticket, .. }),
                ) => {
                    wait(app, Waited::Settle(ticket), None);
                    push(app, request);
                },
                _ => refuse(app, DriveAsked::Settle, forbidden()),
            }
        },
        Request::RestoreRevision {
            id: at,
            revision,
            head,
        } => {
            // Why: discard-ok: a malformed revision id refuses as gone.
            let revision = DocumentRevisionId::try_new(revision.0).ok();
            match document_id(&at).zip(revision) {
                Some((id, revision)) => {
                    let head = head.and_then(|h| DocumentRevisionId::try_new(h.0).ok());
                    wait(app, Waited::Restore(id.clone()), None);
                    push(
                        app,
                        DriveRequest::Restore {
                            id,
                            revision,
                            head,
                            context: None,
                        },
                    );
                },
                None => refuse(app, DriveAsked::RestoreRevision, gone()),
            }
        },
        Request::Body { id, kind, revision } => document::body(app, id, kind, revision.as_ref()),
        Request::Revisions(at) => document::revisions(app, &at),
        _ => {},
    }
}
