//! The sharing, people, comment and thumbnail requests carried out on the
//! Drive client.

use systemprompt_drive::client::{DriveClient, InviteRequest, PublicLinkRequest};
use systemprompt_drive::error::DriveError;
use systemprompt_harness::client::screen::drive::DriveFailure;
use systemprompt_identifiers::{
    ContextId, DocumentCommentId, DocumentId, DocumentInviteId, DocumentRevisionId, PublicLinkId,
    UserId,
};
use systemprompt_models::documents::client::{
    CommentRequest, DriveAnchor, ShareRequest, ThumbnailSize,
};

use super::optimism::OpTicket;
use super::request::DriveAnswer;
use crate::live::destinations::drive::DriveProblem;

// Why: the people a search names at most, as DynWork's share picker reads.
const PEOPLE_LIMIT: usize = 20;

pub(super) type Client<'a> = Result<&'a DriveClient, DriveProblem>;

pub(super) fn fail(error: &DriveError) -> DriveProblem {
    DriveProblem::Failed(DriveFailure::from(error))
}

pub(super) async fn public_links(drive: Client<'_>, id: DocumentId) -> DriveAnswer {
    let result = async { drive?.public_links(&id).await.map_err(|e| fail(&e)) }.await;
    DriveAnswer::PublicLinks { id, result }
}

pub(super) async fn create_link(
    drive: Client<'_>,
    id: DocumentId,
    request: PublicLinkRequest,
) -> DriveAnswer {
    let result = async {
        drive?
            .create_public_link(&id, &request)
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::LinkMade { id, result }
}

pub(super) async fn revoke_link(
    drive: Client<'_>,
    id: DocumentId,
    link: PublicLinkId,
) -> DriveAnswer {
    let result = async {
        drive?
            .revoke_public_link(&id, &link)
            .await
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::LinkRevoked { id, link, result }
}

pub(super) async fn invites(drive: Client<'_>, id: DocumentId) -> DriveAnswer {
    let result = async { drive?.invites(&id).await.map_err(|e| fail(&e)) }.await;
    DriveAnswer::Invites { id, result }
}

pub(super) async fn create_invite(
    drive: Client<'_>,
    id: DocumentId,
    request: InviteRequest,
) -> DriveAnswer {
    let result = async {
        drive?
            .create_invite(&id, &request)
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::InviteMade { id, result }
}

pub(super) async fn revoke_invite(
    drive: Client<'_>,
    id: DocumentId,
    invite: DocumentInviteId,
) -> DriveAnswer {
    let result = async {
        drive?
            .revoke_invite(&id, &invite)
            .await
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::InviteRevoked { id, invite, result }
}

pub(super) async fn grants(drive: Client<'_>, id: DocumentId) -> DriveAnswer {
    let result = async { drive?.grants(&id).await.map_err(|e| fail(&e)) }.await;
    DriveAnswer::Grants { id, result }
}

pub(super) async fn find_people(
    drive: Client<'_>,
    query: String,
    document: Option<DocumentId>,
) -> DriveAnswer {
    let result = async {
        drive?
            .find_people(&query, Some(PEOPLE_LIMIT), document.as_ref())
            .await
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::PeopleFound { query, result }
}

pub(super) async fn people(
    drive: Client<'_>,
    users: Vec<UserId>,
    document: Option<DocumentId>,
) -> DriveAnswer {
    let result = async {
        drive?
            .people(&users, document.as_ref())
            .await
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::People { result }
}

pub(super) async fn comments(drive: Client<'_>, id: DocumentId) -> DriveAnswer {
    let result = async { drive?.comments(&id).await.map_err(|e| fail(&e)) }.await;
    DriveAnswer::Comments { id, result }
}

pub(super) async fn reply(
    drive: Client<'_>,
    id: DocumentId,
    parent: DocumentCommentId,
    body: String,
    context: Option<ContextId>,
) -> DriveAnswer {
    let result = async {
        drive?
            .reply(&id, &parent, &body, context.as_ref())
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Replied { id, result }
}

pub(super) async fn comment(
    drive: Client<'_>,
    id: DocumentId,
    (body, anchor): (String, Option<DriveAnchor>),
    context: Option<ContextId>,
) -> DriveAnswer {
    let request = CommentRequest {
        body,
        anchor,
        parent_id: None,
        mention_options: Vec::new(),
    };
    let result = async {
        drive?
            .create_comment(&id, &request, context.as_ref())
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Commented { id, result }
}

pub(super) async fn share(
    drive: Client<'_>,
    id: DocumentId,
    user: UserId,
    level: String,
) -> DriveAnswer {
    let request = ShareRequest {
        subject_kind: "user".to_owned(),
        subject_value: user.to_string(),
        level,
    };
    let result = async {
        drive?
            .share(&id, &request)
            .await
            .map(drop)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Shared { id, result }
}

pub(super) async fn revoke(drive: Client<'_>, id: DocumentId, grant: String) -> DriveAnswer {
    let result = async { drive?.revoke(&id, &grant).await.map_err(|e| fail(&e)) }.await;
    DriveAnswer::Revoked { id, grant, result }
}

pub(super) async fn resolve(
    drive: Client<'_>,
    ticket: OpTicket,
    id: DocumentId,
    comment: DocumentCommentId,
    reopen: bool,
) -> DriveAnswer {
    let result = async {
        let drive = drive?;
        let answer = if reopen {
            drive.reopen_comment(&id, &comment).await
        } else {
            drive.resolve_comment(&id, &comment).await
        };
        answer.map(Box::new).map_err(|e| fail(&e))
    }
    .await;
    if reopen {
        DriveAnswer::Reopened {
            ticket,
            id,
            comment,
            result,
        }
    } else {
        DriveAnswer::Resolved {
            ticket,
            id,
            comment,
            result,
        }
    }
}

pub(super) async fn thumbnail(
    drive: Client<'_>,
    id: DocumentId,
    size: ThumbnailSize,
    revision: Option<DocumentRevisionId>,
) -> DriveAnswer {
    let result = async {
        drive?
            .thumbnail(&id, size, revision.as_ref())
            .await
            .map(Box::new)
            .map_err(|e| fail(&e))
    }
    .await;
    DriveAnswer::Thumbnail { id, size, result }
}
