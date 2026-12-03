//! Sharing a document: its access read, people found by name, a person
//! granted a level, an address invited, a public link made and copied, and
//! each of them revoked; the document handed to a new owner, and its own
//! address copied.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::super::intent::DriveIntent;
use super::super::port::{DrivePort, DriveRequest};
use super::super::sharing::ShareState;
use super::super::state::{DriveSheet, DriveState};
use crate::row::RowRef;

fn share(s: &mut DriveState) -> Option<&mut ShareState> {
    match &mut s.sheet {
        DriveSheet::Share(share) => Some(share),
        _ => None,
    }
}

fn open<P: DrivePort>(port: &mut P, id: RowRef) {
    let s = port.drive();
    let listed = s.entry(&id).map(|entry| entry.name.clone());
    let read = s
        .reader
        .as_ref()
        .filter(|r| r.id == id)
        .map(|r| r.name.clone());
    let Some(name) = listed.or(read) else {
        return;
    };
    s.people = TextEdit::default();
    s.sheet = DriveSheet::Share(Box::new(ShareState::of(id.clone(), name)));
    port.request(DriveRequest::Access(id));
}

fn find<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    let query = s.people.text.trim().to_owned();
    let Some(share) = share(s) else {
        return;
    };
    share.query.clone_from(&query);
    if query.is_empty() {
        share.found.clear();
        return;
    }
    let id = share.document.clone();
    port.request(DriveRequest::FindPeople { id, query });
}

// Why: one change to who reaches the document, one at a time.
fn change<P: DrivePort>(
    port: &mut P,
    request: impl FnOnce(&ShareState, &str) -> Option<DriveRequest>,
) {
    let s = port.drive();
    let typed = s.people.text.clone();
    let Some(share) = share(s) else {
        return;
    };
    if share.working {
        return;
    }
    let Some(request) = request(share, &typed) else {
        return;
    };
    share.working = true;
    share.failed = None;
    port.request(request);
}

// Why: a change the host kept: the search starts over and the access is
// read again.
pub(super) fn changed<P: DrivePort>(port: &mut P, made: Option<String>) {
    let s = port.drive();
    s.people = TextEdit::default();
    let Some(share) = share(s) else {
        return;
    };
    share.working = false;
    share.query.clear();
    share.found.clear();
    if made.is_some() {
        share.made = made;
    }
    let id = share.document.clone();
    port.request(DriveRequest::Access(id));
}

pub(super) fn dispatch<P: DrivePort>(port: &mut P, intent: DriveIntent) {
    match intent {
        DriveIntent::AskShare(id) => open(port, id),
        DriveIntent::FindPeople => find(port),
        DriveIntent::SetLevel(level) => {
            if let Some(share) = share(port.drive()) {
                share.level = level;
            }
        },
        DriveIntent::ShareWith(person) => change(port, |share, _| {
            Some(DriveRequest::Share {
                id: share.document.clone(),
                person,
                level: share.level,
            })
        }),
        DriveIntent::InviteTyped => change(port, |share, typed| {
            share.invitable(typed).map(|email| DriveRequest::Invite {
                id: share.document.clone(),
                email: email.to_owned(),
                level: share.level,
            })
        }),
        DriveIntent::Revoke(grant) => change(port, |share, _| {
            Some(DriveRequest::Revoke {
                id: share.document.clone(),
                grant,
            })
        }),
        DriveIntent::RevokeInvite(invite) => change(port, |share, _| {
            Some(DriveRequest::RevokeInvite {
                id: share.document.clone(),
                invite,
            })
        }),
        DriveIntent::CreateLink => {
            change(port, |share, _| {
                Some(DriveRequest::CreateLink(share.document.clone()))
            });
        },
        DriveIntent::RevokeLink(link) => change(port, |share, _| {
            Some(DriveRequest::RevokeLink {
                id: share.document.clone(),
                link,
            })
        }),
        DriveIntent::Transfer(person) => change(port, |share, _| {
            Some(DriveRequest::Transfer {
                id: share.document.clone(),
                to: person,
            })
        }),
        DriveIntent::CopyLink(id) => port.request(DriveRequest::CopyLink(id)),
        _ => {
            let made = share(port.drive()).and_then(|share| share.made.clone());
            if let Some(address) = made {
                port.request(DriveRequest::CopyText(address));
            }
        },
    }
}
