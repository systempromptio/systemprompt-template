//! Who may open a document: the access read whole (grants, invites, public
//! links), people found to add, and each change to it.

use std::sync::Arc;

use systemprompt_identifiers::{DocumentInviteId, PublicLinkId, UserId};
use systemprompt_ui_sections::drive::{DriveAnswer, DriveRequest};
use systemprompt_ui_sections::row::RowRef;

use super::{Heard, Inner, document, documents, id, read};

// Why: the kind of subject a grant to one person names on the instance.
const PERSON: &str = "user";

async fn access(inner: &Inner, at: RowRef) -> Heard {
    let drive = documents(inner)?;
    let id = document(&at)?;
    let held = drive.access(id.clone()).await?;
    let links = drive.public_links(id.clone()).await?;
    let invites = drive.invites(id).await?;
    Ok(vec![DriveAnswer::Access {
        id: at,
        sharing: Box::new(read::sharing(&held, &links, &invites)),
    }])
}

pub(super) async fn ask(inner: &Arc<Inner>, request: DriveRequest) -> Heard {
    let drive = documents(inner)?;
    match request {
        DriveRequest::Access(at) => return access(inner, at).await,
        DriveRequest::FindPeople { id: at, query } => {
            let found = drive
                .find_people(query.clone(), Some(document(&at)?))
                .await?;
            return Ok(vec![DriveAnswer::People {
                query,
                found: read::people(&found),
            }]);
        },
        DriveRequest::CreateLink(at) => {
            let made = drive.create_public_link(document(&at)?, None, None).await?;
            return Ok(vec![DriveAnswer::LinkMade(made.path)]);
        },
        DriveRequest::Share {
            id: at,
            person,
            level,
        } => {
            let level = read::level(level);
            drive
                .share(document(&at)?, PERSON.to_owned(), person.0, level)
                .await?;
        },
        DriveRequest::Invite {
            id: at,
            email,
            level,
        } => {
            drive
                .invite(document(&at)?, email, read::level(level), None)
                .await?;
        },
        DriveRequest::Revoke { id: at, grant } => drive.revoke(document(&at)?, grant.0).await?,
        DriveRequest::RevokeInvite { id: at, invite } => {
            let invite = id(DocumentInviteId::try_new(invite.as_str()))?;
            drive.revoke_invite(document(&at)?, invite).await?;
        },
        DriveRequest::RevokeLink { id: at, link } => {
            let link = id(PublicLinkId::try_new(link.as_str()))?;
            drive.revoke_public_link(document(&at)?, link).await?;
        },
        DriveRequest::Transfer { id: at, to } => {
            let to = id(UserId::try_new(to.as_str()))?;
            // Why: discard-ok: the answer is only Shared; the access is read again.
            drop(drive.transfer(document(&at)?, to).await?);
        },
        _ => return Ok(Vec::new()),
    }
    Ok(vec![DriveAnswer::Shared])
}
