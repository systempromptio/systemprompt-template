//! The Drive's actions as this window holds them.
//!
//! The open document's sharing, people and comments, the thumbnails read,
//! the uploads, the watch and every failure named by the action it met.

use std::collections::HashMap;

use systemprompt_drive::client::{
    DriveInvite, DriveInviteMade, DrivePublicLink, DrivePublicLinkMade, DriveThumbnail,
};
use systemprompt_drive::view::DocumentItem;
use systemprompt_identifiers::{DocumentCommentId, DocumentFolderId, DocumentId, UserId};
use systemprompt_models::documents::client::{
    DriveComment, DriveDetail, DriveFolder, DriveGrant, DrivePerson, DriveScope, ThumbnailSize,
};

use super::abilities::{DriveAbilities, DriveAbility};
use super::optimism::{OpTicket, Optimism};
use super::request::DriveRequest;
use super::upload::DriveUploads;
use super::watch::DriveWatch;
use crate::live::destinations::drive::DriveProblem;

// Why: the thumbnails kept at once; the oldest goes first.
const THUMBNAILS_KEPT: usize = 256;
// Why: the failures kept for the window to name; the oldest goes first.
const FAULTS_KEPT: usize = 32;

/// The action a failure met.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveVerb {
    List,
    Search,
    Open,
    Rename,
    RenameFolder,
    Move,
    MoveFolder,
    Subfolders,
    CreateFolder,
    CreateDocument,
    Owners,
    Trash,
    Untrash,
    Restore,
    Copy,
    Transfer,
    PublicLinks,
    CreatePublicLink,
    RevokePublicLink,
    Invites,
    CreateInvite,
    RevokeInvite,
    Grants,
    FindPeople,
    People,
    Comments,
    Comment,
    Share,
    Revoke,
    Reply,
    Resolve,
    Reopen,
    Thumbnail,
    Upload,
}

/// One failure, named by what it met and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveFault {
    pub verb: DriveVerb,
    pub problem: DriveProblem,
}

/// The Drive's actions as this window holds them.
#[derive(Debug, Clone, Default)]
pub struct DriveActions {
    // Why: the listing on show, changed ahead of the instance by a write.
    pub items: Vec<DocumentItem>,
    pub cursor: Option<String>,
    pub scope: Option<DriveScope>,
    pub showing: Option<DocumentFolderId>,
    // Why: the folders read so far, by their parent (`None` is the Drive's
    // root), the browser's rows and the move picker's choices.
    pub folders: HashMap<Option<DocumentFolderId>, Vec<DriveFolder>>,
    // Why: who owns each document listed, and the names read for owners; the
    // owner of a document this person owns is them.
    pub owners: HashMap<DocumentId, UserId>,
    pub owner_names: HashMap<UserId, Option<String>>,
    pub me: Option<UserId>,
    pub generation: u64,
    pub optimism: Optimism,
    pub open: Option<Box<DriveDetail>>,
    pub links: Vec<DrivePublicLink>,
    // Why: the token of a link or invite is only in the answer that made
    // it, kept to be shown once.
    pub made_link: Option<Box<DrivePublicLinkMade>>,
    pub invites: Vec<DriveInvite>,
    pub made_invite: Option<Box<DriveInviteMade>>,
    pub grants: Vec<DriveGrant>,
    pub comments: Vec<DriveComment>,
    // Why: each comment changed ahead of the instance, as it was.
    pub comments_held: Vec<(OpTicket, DriveComment)>,
    pub people: Vec<DrivePerson>,
    pub found: Vec<DrivePerson>,
    pub thumbnails: Vec<(DocumentId, ThumbnailSize, DriveThumbnail)>,
    pub uploads: DriveUploads,
    pub watch: DriveWatch,
    pub faults: Vec<DriveFault>,
    next_ticket: u64,
}

impl DriveActions {
    pub(super) fn fault(&mut self, verb: DriveVerb, problem: DriveProblem) {
        if self.faults.len() == FAULTS_KEPT {
            self.faults.remove(0);
        }
        self.faults.push(DriveFault { verb, problem });
    }

    pub(super) fn keep_thumbnail(
        &mut self,
        id: DocumentId,
        size: ThumbnailSize,
        thumb: DriveThumbnail,
    ) {
        self.thumbnails
            .retain(|(i, s, _)| !(i == &id && *s == size));
        if self.thumbnails.len() == THUMBNAILS_KEPT {
            self.thumbnails.remove(0);
        }
        self.thumbnails.push((id, size, thumb));
    }

    // Why: the open document states this person's access itself, so a
    // document opened from a tab, a link or another folder is not judged by
    // a listing that does not hold it; the listing answers for the rest.
    #[must_use]
    pub fn abilities(&self, id: &DocumentId) -> DriveAbilities {
        if let Some(open) = self.open.as_ref().filter(|d| &d.document.id == id) {
            let stated = DriveAbilities::stated(&open.my_access);
            if stated.level.is_some() {
                return stated;
            }
        }
        self.items
            .iter()
            .find(|i| &i.id == id)
            .map_or_else(DriveAbilities::default, DriveAbilities::of)
    }

    fn allowed(&self, id: &DocumentId, ability: DriveAbility) -> bool {
        self.abilities(id).allows(ability)
    }

    pub fn list(&mut self, scope: DriveScope, folder: Option<DocumentFolderId>) -> DriveRequest {
        self.generation = self.generation.wrapping_add(1);
        self.scope = Some(scope.clone());
        self.showing.clone_from(&folder);
        self.cursor = None;
        DriveRequest::List {
            generation: self.generation,
            scope,
            folder,
            cursor: None,
        }
    }

    #[must_use]
    pub fn more(&self) -> Option<DriveRequest> {
        Some(DriveRequest::List {
            generation: self.generation,
            scope: self.scope.clone()?,
            folder: self.showing.clone(),
            cursor: Some(self.cursor.clone()?),
        })
    }

    pub fn search(&mut self, text: String, scope: DriveScope) -> DriveRequest {
        self.generation = self.generation.wrapping_add(1);
        self.scope = Some(scope.clone());
        self.cursor = None;
        DriveRequest::Search {
            generation: self.generation,
            text,
            scope,
        }
    }

    // Why: each write is offered only while this person may make it; the
    // listing shows it at once and the answer settles or puts it back.
    pub fn rename(&mut self, id: &DocumentId, name: &str) -> Option<DriveRequest> {
        if !self.allowed(id, DriveAbility::Rename) || name.trim().is_empty() {
            return None;
        }
        let ticket = self.optimism.rename(&mut self.items, id, name)?;
        Some(DriveRequest::Rename {
            ticket,
            id: id.clone(),
            name: name.to_owned(),
        })
    }

    pub fn move_to(
        &mut self,
        id: &DocumentId,
        to: Option<DocumentFolderId>,
    ) -> Option<DriveRequest> {
        if !self.allowed(id, DriveAbility::Move) {
            return None;
        }
        let showing = self.showing.clone();
        let ticket = self
            .optimism
            .moved(&mut self.items, id, to.as_ref(), showing.as_ref())?;
        Some(DriveRequest::Move {
            ticket,
            id: id.clone(),
            to,
        })
    }

    pub fn trash(&mut self, id: &DocumentId) -> Option<DriveRequest> {
        if !self.allowed(id, DriveAbility::Trash) {
            return None;
        }
        let ticket = self.optimism.trash(&mut self.items, id)?;
        Some(DriveRequest::Trash {
            ticket,
            id: id.clone(),
        })
    }

    pub fn transfer(&self, id: &DocumentId, to: UserId) -> Option<DriveRequest> {
        self.allowed(id, DriveAbility::Transfer)
            .then(|| DriveRequest::Transfer { id: id.clone(), to })
    }

    pub fn resolve(
        &mut self,
        id: &DocumentId,
        comment: &DocumentCommentId,
        reopen: bool,
    ) -> Option<DriveRequest> {
        if !self.allowed(id, DriveAbility::Resolve) {
            return None;
        }
        let held = self.comments.iter_mut().find(|c| &c.id == comment)?;
        self.next_ticket = self.next_ticket.wrapping_add(1);
        let ticket = OpTicket(self.next_ticket);
        self.comments_held.retain(|(_, c)| &c.id != comment);
        self.comments_held.push((ticket, held.clone()));
        held.resolved_at = (!reopen).then(|| chrono::Utc::now().to_rfc3339());
        let (id, comment) = (id.clone(), comment.clone());
        Some(if reopen {
            DriveRequest::Reopen {
                ticket,
                id,
                comment,
            }
        } else {
            DriveRequest::Resolve {
                ticket,
                id,
                comment,
            }
        })
    }
}
