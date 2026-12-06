//! The instance's documents as the Drive section reads them.
//!
//! A listing's folders and documents as entries, an open document with its
//! comments and revisions, who holds access, and a failed call as the section's
//! problem. Instants the Drive serves as text are parsed here; one that does
//! not parse is left out.

use chrono::{DateTime, Utc};
use systemprompt_mobile::{
    AccessLevel, DocumentListSnapshot, DocumentScope, DocumentSnapshot, DriveAccess, DriveGrant,
    DriveInvite, DrivePublicLink, FeatureFault, FeaturePhase, MobileError,
};
use systemprompt_models::documents::client::{
    DriveComment, DriveDocument, DriveFolder, DrivePerson, DriveRevision,
};
use systemprompt_ui_sections::drive::DriveProblem;
use systemprompt_ui_sections::drive::model::{
    Access, Comment, Crumb, DocKind, DriveOpened, DriveScope, Entry, EntryKind, Listing, Revision,
};
use systemprompt_ui_sections::drive::sharing::{Grant, Invite, Person, PublicLink, Sharing};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::InstanceFault;

use super::scheduled::instance_fault;

fn at(id: &impl ToString) -> RowRef {
    RowRef(id.to_string())
}

fn instant(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

// Why: an access the instance names in a word this build does not know
// reads as the least, so nothing is offered that may be refused.
fn access(word: &str) -> Access {
    match word {
        "own" | "owner" => Access::Own,
        "share" => Access::Share,
        "edit" => Access::Edit,
        "comment" => Access::Comment,
        _ => Access::View,
    }
}

#[must_use]
pub const fn level(access: Access) -> AccessLevel {
    match access {
        Access::View => AccessLevel::View,
        Access::Comment => AccessLevel::Comment,
        Access::Edit => AccessLevel::Edit,
        Access::Share => AccessLevel::Share,
        Access::Own => AccessLevel::Own,
    }
}

const fn held(level: AccessLevel) -> Access {
    match level {
        AccessLevel::View => Access::View,
        AccessLevel::Comment => Access::Comment,
        AccessLevel::Edit => Access::Edit,
        AccessLevel::Share => Access::Share,
        AccessLevel::Own => Access::Own,
    }
}

#[must_use]
pub const fn scope(scope: DriveScope) -> DocumentScope {
    match scope {
        DriveScope::Recent => DocumentScope::Recent,
        DriveScope::Mine => DocumentScope::Mine,
        DriveScope::Shared => DocumentScope::Shared,
    }
}

const fn fault(fault: &FeatureFault) -> DriveProblem {
    match instance_fault(fault) {
        InstanceFault::Network => DriveProblem::Unreachable,
        other => DriveProblem::Instance(other),
    }
}

// Why: a failed call as the section says it: the network apart (the phone
// may be offline), every refusal of the instance by its kind.
#[must_use]
pub const fn problem(error: &MobileError) -> DriveProblem {
    let instance = match error {
        MobileError::Network => return DriveProblem::Unreachable,
        MobileError::Faulted { fault: held } => return fault(held),
        MobileError::NotFound => InstanceFault::Gone,
        MobileError::Forbidden => InstanceFault::Forbidden,
        MobileError::PolicyDenied => InstanceFault::Policy,
        MobileError::LimitRefused { .. } => InstanceFault::Limit,
        MobileError::VersionTooOld => InstanceFault::TooOld,
        MobileError::NotSignedIn | MobileError::CredentialRejected => InstanceFault::SignIn,
        MobileError::Refused { status } => InstanceFault::Answer(Some(*status)),
        _ => InstanceFault::Answer(None),
    };
    DriveProblem::Instance(instance)
}

// Why: a listing that failed outright has no rows to show; one gone stale
// still shows what it held.
#[must_use]
pub const fn failed(phase: &FeaturePhase) -> Option<DriveProblem> {
    match phase {
        FeaturePhase::Error { fault: held } => Some(fault(held)),
        _ => None,
    }
}

fn owner(people: &[DrivePerson], id: &str) -> String {
    people
        .iter()
        .find(|person| person.user_id.as_str() == id)
        .and_then(|person| person.name.clone().or_else(|| person.email.clone()))
        .unwrap_or_default()
}

#[must_use]
pub fn document(document: &DriveDocument, people: &[DrivePerson]) -> Entry {
    Entry {
        id: at(&document.id),
        kind: EntryKind::Document(DocKind::of(&document.format, &document.mime_type)),
        name: document.name.clone(),
        owner: owner(people, document.owner_user_id.as_str()),
        modified: instant(&document.updated_at),
        size: document.size_bytes,
        access: document.my_access.as_deref().map_or(Access::View, access),
    }
}

// Why: a folder carries no access of its own: the person's own folders are
// theirs, a folder reached through a share is read.
#[must_use]
pub fn folder(folder: &DriveFolder, people: &[DrivePerson], mine: bool) -> Entry {
    Entry {
        id: at(&folder.id),
        kind: EntryKind::Folder,
        name: folder.name.clone(),
        owner: owner(people, folder.owner_user_id.as_str()),
        modified: instant(&folder.updated_at),
        size: None,
        access: if mine { Access::Own } else { Access::View },
    }
}

#[must_use]
pub fn listing(snapshot: &DocumentListSnapshot) -> Listing {
    let mine = !matches!(snapshot.scope, Some(DocumentScope::Shared));
    let people = &snapshot.people;
    let folders = snapshot.folders.iter().map(|f| folder(f, people, mine));
    let documents = snapshot.documents.iter().map(|d| document(d, people));
    Listing {
        entries: folders.chain(documents).collect(),
        more: snapshot.has_next_page,
    }
}

#[must_use]
pub fn folders(snapshot: &DocumentListSnapshot) -> Vec<Crumb> {
    snapshot
        .folders
        .iter()
        .map(|folder| Crumb {
            id: at(&folder.id),
            name: folder.name.clone(),
        })
        .collect()
}

#[must_use]
pub fn opened(snapshot: &DocumentSnapshot) -> Option<DriveOpened> {
    let detail = snapshot.detail.as_ref()?;
    let document = &detail.document;
    Some(DriveOpened {
        id: at(&document.id),
        name: document.name.clone(),
        kind: DocKind::of(&document.format, &document.mime_type),
        access: access(&detail.my_access),
        path: detail.folder_path.clone(),
        head: at(&detail.head.id),
    })
}

fn comment(comment: &DriveComment) -> Comment {
    Comment {
        id: at(&comment.id),
        author: comment.author_name.clone().unwrap_or_default(),
        body: comment.body.clone(),
        at: instant(&comment.created_at),
        resolved: comment.resolved_at.is_some(),
        reply: comment.parent_id.is_some(),
        anchor: comment.anchor.as_ref().map(|a| a.node.clone()),
        parent: comment.parent_id.as_ref().map(at),
    }
}

#[must_use]
pub fn comments(snapshot: &DocumentSnapshot) -> Vec<Comment> {
    snapshot.comments.iter().map(comment).collect()
}

#[must_use]
pub fn revisions(all: &[DriveRevision], people: &[DrivePerson]) -> Vec<Revision> {
    all.iter()
        .map(|revision| Revision {
            id: at(&revision.id),
            author: owner(people, revision.author_user_id.as_str()),
            message: revision.message.clone(),
            at: instant(&revision.created_at),
            by_agent: revision.actor_kind == "agent",
        })
        .collect()
}

fn grant(grant: &DriveGrant) -> Grant {
    Grant {
        id: at(&grant.grant_id),
        user: (grant.subject_kind == "user").then(|| at(&grant.subject_value)),
        name: grant
            .display_name
            .clone()
            .unwrap_or_else(|| grant.subject_value.clone()),
        level: access(&grant.level),
        inherited_from: grant.inherited_from.as_ref().map(|from| from.name.clone()),
    }
}

// Why: revoked links and invites are left out; the sheet lists what
// still opens the document.
#[must_use]
pub fn sharing(
    access: &DriveAccess,
    links: &[DrivePublicLink],
    invites: &[DriveInvite],
) -> Sharing {
    Sharing {
        owner: access.owner.clone(),
        grants: access
            .grants
            .iter()
            .chain(&access.inherited)
            .map(grant)
            .collect(),
        links: links
            .iter()
            .filter(|link| link.revoked_at.is_none())
            .map(|link| PublicLink {
                id: at(&link.id),
                expires: instant(&link.expires_at),
                opened: link.open_count.max(0).unsigned_abs(),
                protected: link.has_password,
            })
            .collect(),
        invites: invites
            .iter()
            .filter(|invite| invite.revoked_at.is_none())
            .map(|invite| Invite {
                id: at(&invite.id),
                email: invite.email.clone(),
                level: held(invite.level),
                claimed: invite.claimed_at.is_some(),
            })
            .collect(),
    }
}

#[must_use]
pub fn people(found: &[DrivePerson]) -> Vec<Person> {
    found
        .iter()
        .map(|person| Person {
            id: at(&person.user_id),
            name: person
                .name
                .clone()
                .or_else(|| person.email.clone())
                .unwrap_or_default(),
            email: person.email.clone(),
            access: person.access.as_deref().map(access),
        })
        .collect()
}
