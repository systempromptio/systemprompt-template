//! Who reaches a document, read for the section from the window's three
//! reads (its grants, its public links and its invites) and answered once
//! all three have come back.

use systemprompt_drive::client::{DriveInvite, DrivePublicLink};
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::access::AccessLevel;
use systemprompt_models::documents::client::DriveGrant;
use systemprompt_ui_sections::drive::model::Access;
use systemprompt_ui_sections::drive::sharing::{Grant, Invite, PublicLink, Sharing};
use systemprompt_ui_sections::drive::{DriveAnswer as Answer, DriveAsked, answer};
use systemprompt_ui_sections::row::RowRef;

use super::super::actions::DriveRequest;
use super::carry::push;
use super::entries::{access, owner, when};
use super::{document_id, gone, problem, refuse, row, session};
use crate::live::LiveApp;
use crate::live::destinations::drive::DriveProblem;

#[derive(Debug, Clone)]
pub(super) struct ShareRead {
    id: DocumentId,
    grants: Option<Vec<DriveGrant>>,
    links: Option<Vec<DrivePublicLink>>,
    invites: Option<Vec<DriveInvite>>,
}

pub(super) enum Part {
    Grants(Vec<DriveGrant>),
    Links(Vec<DrivePublicLink>),
    Invites(Vec<DriveInvite>),
}

pub(super) fn read(app: &mut LiveApp, at: &RowRef) {
    let Some(id) = document_id(at) else {
        return refuse(app, DriveAsked::Access, gone());
    };
    session(app).sharing = Some(ShareRead {
        id: id.clone(),
        grants: None,
        links: None,
        invites: None,
    });
    push(app, DriveRequest::Grants(id.clone()));
    push(app, DriveRequest::PublicLinks(id.clone()));
    push(app, DriveRequest::Invites(id));
}

const fn level(level: AccessLevel) -> Access {
    match level {
        AccessLevel::View => Access::View,
        AccessLevel::Comment => Access::Comment,
        AccessLevel::Edit => Access::Edit,
        AccessLevel::Share => Access::Share,
        AccessLevel::Own => Access::Own,
    }
}

fn sharing(app: &LiveApp, read: ShareRead) -> Sharing {
    let owner = app
        .drive
        .actions
        .open
        .as_ref()
        .filter(|detail| detail.document.id == read.id)
        .map(|detail| owner(app, &detail.document.owner_user_id))
        .unwrap_or_default();
    Sharing {
        owner,
        grants: read
            .grants
            .unwrap_or_default()
            .into_iter()
            .map(|g| Grant {
                id: RowRef(g.grant_id),
                user: (g.subject_kind == "user").then(|| RowRef(g.subject_value.clone())),
                name: g.display_name.unwrap_or(g.subject_value),
                level: access(Some(&g.level)),
                inherited_from: g.inherited_from.map(|f| f.name),
            })
            .collect(),
        links: read
            .links
            .unwrap_or_default()
            .into_iter()
            .filter(|l| l.revoked_at.is_none())
            .map(|l| PublicLink {
                id: row(&l.id),
                expires: when(&l.expires_at),
                opened: u64::try_from(l.open_count).unwrap_or(0),
                protected: l.has_password,
            })
            .collect(),
        invites: read
            .invites
            .unwrap_or_default()
            .into_iter()
            .filter(|i| i.revoked_at.is_none())
            .map(|i| Invite {
                id: row(&i.id),
                email: i.email,
                level: level(i.level),
                claimed: i.claimed_at.is_some(),
            })
            .collect(),
    }
}

pub(super) fn heard(app: &mut LiveApp, id: &DocumentId, part: Result<Part, DriveProblem>) {
    let Some(held) = session(app).sharing.as_mut().filter(|read| &read.id == id) else {
        return;
    };
    match part {
        Ok(Part::Grants(grants)) => held.grants = Some(grants),
        Ok(Part::Links(links)) => held.links = Some(links),
        Ok(Part::Invites(invites)) => held.invites = Some(invites),
        Err(fault) => {
            session(app).sharing = None;
            return refuse(app, DriveAsked::Access, problem(fault));
        },
    }
    let whole = held.grants.is_some() && held.links.is_some() && held.invites.is_some();
    if !whole {
        return;
    }
    let Some(read) = session(app).sharing.take() else {
        return;
    };
    let id = row(&read.id);
    let sharing = Box::new(sharing(app, read));
    answer(app, Answer::Access { id, sharing });
}
