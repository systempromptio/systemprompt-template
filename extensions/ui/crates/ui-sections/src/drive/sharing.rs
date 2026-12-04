//! Who reaches the document being shared: the people granted, the public
//! links, the invites sent by address, and the people a search found.

use chrono::{DateTime, Utc};

use super::model::Access;
use super::problem::DriveProblem;
use crate::row::RowRef;

/// Someone the instance knows, as a search for people found them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub id: RowRef,
    pub name: String,
    pub email: Option<String>,
    // Why: what they already hold on this document, when anything.
    pub access: Option<Access>,
}

/// One grant on the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    pub id: RowRef,
    // Why: the person the grant is to, by their user id, which a host keys
    // their row and their level by; none when the grant is not to a person.
    pub user: Option<RowRef>,
    pub name: String,
    pub level: Access,
    // Why: the folder a grant comes down from; such a grant is revoked there.
    pub inherited_from: Option<String>,
}

/// One public link; its address is shown once, when it is made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicLink {
    pub id: RowRef,
    pub expires: Option<DateTime<Utc>>,
    pub opened: u64,
    pub protected: bool,
}

/// One invite sent to an address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invite {
    pub id: RowRef,
    pub email: String,
    pub level: Access,
    pub claimed: bool,
}

/// What the host read of a document's access.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sharing {
    pub owner: String,
    pub grants: Vec<Grant>,
    pub links: Vec<PublicLink>,
    pub invites: Vec<Invite>,
}

/// The Share sheet of one document.
#[derive(Debug, Clone, Default)]
pub struct ShareState {
    pub document: RowRef,
    pub name: String,
    // Why: `None` until the host's read answers.
    pub held: Option<Sharing>,
    pub failed: Option<DriveProblem>,
    // Why: the query the people shown answer.
    pub query: String,
    pub found: Vec<Person>,
    pub level: Access,
    // Why: the address of the link just made, said once so it can be copied.
    pub made: Option<String>,
    pub working: bool,
}

impl ShareState {
    #[must_use]
    pub fn of(document: RowRef, name: String) -> Self {
        Self {
            document,
            name,
            ..Self::default()
        }
    }

    // Why: what is typed is an address no person found carries: an invite.
    #[must_use]
    pub fn invitable<'a>(&self, typed: &'a str) -> Option<&'a str> {
        let typed = typed.trim();
        let address = typed.split_once('@').is_some_and(|(name, host)| {
            !name.is_empty() && host.contains('.') && !typed.contains(char::is_whitespace)
        });
        let known = self
            .found
            .iter()
            .any(|person| person.email.as_deref() == Some(typed));
        (address && !known).then_some(typed)
    }
}
