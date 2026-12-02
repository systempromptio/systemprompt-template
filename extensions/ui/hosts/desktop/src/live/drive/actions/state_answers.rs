//! Each Drive answer applied to the actions' state.
//!
//! A listing for the read it answers, a write settled or put back, and every
//! failure named.

use systemprompt_drive::client::DriveThumbnail;
use systemprompt_drive::view::DocumentItem;
use systemprompt_identifiers::{DocumentCommentId, DocumentId};
use systemprompt_models::documents::client::{DriveComment, DriveListing, ThumbnailSize};

use super::optimism::OpTicket;
use super::request::DriveAnswer;
use super::state::{DriveActions, DriveVerb};
use super::upload::UploadFault;
use crate::live::destinations::drive::DriveProblem;

impl DriveActions {
    fn listed(
        &mut self,
        verb: DriveVerb,
        generation: u64,
        result: Result<DriveListing, DriveProblem>,
    ) {
        if generation != self.generation {
            return;
        }
        match result {
            Ok(listing) => {
                let paged = self.cursor.is_some();
                let fresh = listing.documents.iter().map(DocumentItem::from);
                if paged {
                    self.items.extend(fresh);
                } else {
                    self.items = fresh.collect();
                }
                self.cursor = listing.next_cursor;
            },
            Err(problem) => self.fault(verb, problem),
        }
    }

    fn written(
        &mut self,
        verb: DriveVerb,
        ticket: OpTicket,
        id: &DocumentId,
        result: Result<Option<DocumentItem>, DriveProblem>,
    ) {
        match result {
            Ok(answer) => {
                self.optimism.settle(&mut self.items, ticket, id, answer);
            },
            Err(problem) => {
                self.optimism.put_back(&mut self.items, ticket, id);
                self.fault(verb, problem);
            },
        }
    }

    fn commented(
        &mut self,
        verb: DriveVerb,
        ticket: OpTicket,
        comment: &DocumentCommentId,
        result: Result<Box<DriveComment>, DriveProblem>,
    ) {
        let held = self
            .comments_held
            .iter()
            .position(|(t, c)| *t == ticket && &c.id == comment);
        let prior = held.map(|at| self.comments_held.swap_remove(at).1);
        let slot = self.comments.iter_mut().find(|c| &c.id == comment);
        match (result, slot) {
            (Ok(answer), Some(slot)) => *slot = *answer,
            (Ok(_), None) => {},
            (Err(problem), slot) => {
                if let (Some(prior), Some(slot)) = (prior, slot) {
                    *slot = prior;
                }
                self.fault(verb, problem);
            },
        }
    }

    fn uploaded(
        &mut self,
        ticket: super::upload::UploadTicket,
        result: Result<Box<systemprompt_models::documents::client::DriveCreated>, UploadFault>,
    ) {
        match result {
            Ok(created) => {
                let item = DocumentItem::from(&created.document);
                self.uploads.finished(ticket, Ok(item.id.clone()));
                if item.folder_id == self.showing && !self.items.iter().any(|i| i.id == item.id) {
                    self.items.insert(0, item);
                }
            },
            Err(fault) => {
                if let UploadFault::Problem(problem) = fault {
                    self.fault(DriveVerb::Upload, problem);
                }
                self.uploads.finished(ticket, Err(fault));
            },
        }
    }

    pub fn on_answer(&mut self, answer: DriveAnswer) {
        if let Some(sharing) = self.on_document(answer) {
            self.on_sharing(sharing);
        }
    }

    // Why: the listing and lifecycle answers; any other is handed back.
    fn on_document(&mut self, answer: DriveAnswer) -> Option<DriveAnswer> {
        match answer {
            DriveAnswer::Listed { generation, result } => {
                self.listed(DriveVerb::List, generation, result);
            },
            DriveAnswer::Searched { generation, result } => {
                self.listed(DriveVerb::Search, generation, result);
            },
            DriveAnswer::Opened { result, .. } => match result {
                Ok(detail) => self.open = Some(detail),
                Err(problem) => self.fault(DriveVerb::Open, problem),
            },
            DriveAnswer::Renamed { ticket, id, result } => {
                self.written(
                    DriveVerb::Rename,
                    ticket,
                    &id,
                    result.map(|d| Some(DocumentItem::from(&*d))),
                );
            },
            DriveAnswer::Moved { ticket, id, result } => {
                self.written(
                    DriveVerb::Move,
                    ticket,
                    &id,
                    result.map(|d| Some(DocumentItem::from(&*d))),
                );
            },
            DriveAnswer::Trashed { ticket, id, result } => {
                self.written(DriveVerb::Trash, ticket, &id, result.map(|()| None));
            },
            DriveAnswer::Untrashed { result, .. } => match result {
                Ok(document) => {
                    let item = DocumentItem::from(&*document);
                    if item.folder_id == self.showing && !self.items.iter().any(|i| i.id == item.id)
                    {
                        self.items.push(item);
                    }
                },
                Err(problem) => self.fault(DriveVerb::Untrash, problem),
            },
            DriveAnswer::Transferred { id, result } => match result {
                Ok(document) => {
                    if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                        *item = DocumentItem::from(&*document);
                    }
                },
                Err(problem) => self.fault(DriveVerb::Transfer, problem),
            },
            DriveAnswer::FolderRenamed { result, .. } => {
                self.only_fault(DriveVerb::RenameFolder, result.map(drop));
            },
            DriveAnswer::FolderMoved { result, .. } => {
                self.only_fault(DriveVerb::MoveFolder, result.map(drop));
            },
            DriveAnswer::Restored { result, .. } => {
                self.only_fault(DriveVerb::Restore, result.map(drop));
            },
            DriveAnswer::Copied { result, .. } => match result {
                Ok(created) => {
                    let item = DocumentItem::from(&created.document);
                    if item.folder_id == self.showing {
                        self.items.push(item);
                    }
                },
                Err(problem) => self.fault(DriveVerb::Copy, problem),
            },
            other => return Some(other),
        }
        None
    }

    // Why: what `on_document` handed back: sharing, people, comments,
    // thumbnails and uploads.
    #[expect(
        clippy::too_many_lines,
        reason = "one match over every answer, read top to bottom"
    )]
    fn on_sharing(&mut self, answer: DriveAnswer) {
        match answer {
            DriveAnswer::PublicLinks { result, .. } => match result {
                Ok(links) => self.links = links,
                Err(problem) => self.fault(DriveVerb::PublicLinks, problem),
            },
            DriveAnswer::LinkMade { result, .. } => match result {
                Ok(made) => {
                    self.links.push(made.link.clone());
                    self.made_link = Some(made);
                },
                Err(problem) => self.fault(DriveVerb::CreatePublicLink, problem),
            },
            DriveAnswer::LinkRevoked { link, result, .. } => match result {
                Ok(()) => self.links.retain(|l| l.id != link),
                Err(problem) => self.fault(DriveVerb::RevokePublicLink, problem),
            },
            DriveAnswer::Invites { result, .. } => match result {
                Ok(invites) => self.invites = invites,
                Err(problem) => self.fault(DriveVerb::Invites, problem),
            },
            DriveAnswer::InviteMade { result, .. } => match result {
                Ok(made) => {
                    self.invites.push(made.invite.clone());
                    self.made_invite = Some(made);
                },
                Err(problem) => self.fault(DriveVerb::CreateInvite, problem),
            },
            DriveAnswer::InviteRevoked { invite, result, .. } => match result {
                Ok(()) => self.invites.retain(|i| i.id != invite),
                Err(problem) => self.fault(DriveVerb::RevokeInvite, problem),
            },
            DriveAnswer::Grants { result, .. } => match result {
                Ok(grants) => self.grants = grants,
                Err(problem) => self.fault(DriveVerb::Grants, problem),
            },
            DriveAnswer::PeopleFound { result, .. } => match result {
                Ok(people) => self.found = people,
                Err(problem) => self.fault(DriveVerb::FindPeople, problem),
            },
            DriveAnswer::People { result } => match result {
                Ok(people) => self.people = people,
                Err(problem) => self.fault(DriveVerb::People, problem),
            },
            DriveAnswer::Comments { result, .. } => match result {
                Ok(comments) => self.comments = comments,
                Err(problem) => self.fault(DriveVerb::Comments, problem),
            },
            DriveAnswer::Replied { result, .. } => match result {
                Ok(comment) => self.comments.push(*comment),
                Err(problem) => self.fault(DriveVerb::Reply, problem),
            },
            DriveAnswer::Commented { result, .. } => match result {
                Ok(comment) => self.comments.push(*comment),
                Err(problem) => self.fault(DriveVerb::Comment, problem),
            },
            DriveAnswer::Shared { result, .. } => self.only_fault(DriveVerb::Share, result),
            DriveAnswer::Revoked { grant, result, .. } => match result {
                Ok(()) => self.grants.retain(|g| g.grant_id != grant),
                Err(problem) => self.fault(DriveVerb::Revoke, problem),
            },
            DriveAnswer::Resolved {
                ticket,
                comment,
                result,
                ..
            } => {
                self.commented(DriveVerb::Resolve, ticket, &comment, result);
            },
            DriveAnswer::Reopened {
                ticket,
                comment,
                result,
                ..
            } => {
                self.commented(DriveVerb::Reopen, ticket, &comment, result);
            },
            DriveAnswer::Thumbnail { id, size, result } => self.thumbnail(id, size, result),
            DriveAnswer::UploadProgress { ticket, progress } => {
                self.uploads.progress(ticket, progress);
            },
            DriveAnswer::Uploaded { ticket, result } => self.uploaded(ticket, result),
            // Why: `on_document` applied every other answer already.
            _ => {},
        }
    }

    fn thumbnail(
        &mut self,
        id: DocumentId,
        size: ThumbnailSize,
        result: Result<Box<DriveThumbnail>, DriveProblem>,
    ) {
        match result {
            Ok(thumb) => self.keep_thumbnail(id, size, *thumb),
            Err(problem) => self.fault(DriveVerb::Thumbnail, problem),
        }
    }

    fn only_fault(&mut self, verb: DriveVerb, result: Result<(), DriveProblem>) {
        if let Err(problem) = result {
            self.fault(verb, problem);
        }
    }
}
