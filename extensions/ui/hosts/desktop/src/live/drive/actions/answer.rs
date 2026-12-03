//! What one Drive request answered, carrying what it was asked about.

use systemprompt_drive::UploadProgress;
use systemprompt_drive::client::{
    DriveInvite, DriveInviteMade, DrivePublicLink, DrivePublicLinkMade, DriveThumbnail, EditOutcome,
};
use systemprompt_identifiers::{
    DocumentCommentId, DocumentFolderId, DocumentId, DocumentInviteId, PublicLinkId,
};
use systemprompt_models::documents::client::{
    DriveComment, DriveCreated, DriveDetail, DriveDocument, DriveFolder, DriveGrant, DriveListing,
    DrivePerson, ThumbnailSize,
};

use super::optimism::OpTicket;
use super::upload::{UploadFault, UploadTicket};
use crate::live::destinations::drive::DriveProblem;

/// What one Drive request answered, carrying what it was asked about.
#[derive(Debug, Clone)]
pub enum DriveAnswer {
    Listed {
        generation: u64,
        result: Result<DriveListing, DriveProblem>,
    },
    Searched {
        generation: u64,
        result: Result<DriveListing, DriveProblem>,
    },
    Opened {
        id: DocumentId,
        result: Result<Box<DriveDetail>, DriveProblem>,
    },
    Renamed {
        ticket: OpTicket,
        id: DocumentId,
        result: Result<Box<DriveDocument>, DriveProblem>,
    },
    FolderRenamed {
        id: DocumentFolderId,
        result: Result<DriveFolder, DriveProblem>,
    },
    Moved {
        ticket: OpTicket,
        id: DocumentId,
        result: Result<Box<DriveDocument>, DriveProblem>,
    },
    FolderMoved {
        id: DocumentFolderId,
        result: Result<DriveFolder, DriveProblem>,
    },
    Subfolders {
        parent: Option<DocumentFolderId>,
        result: Result<Vec<DriveFolder>, DriveProblem>,
    },
    FolderCreated {
        result: Result<DriveFolder, DriveProblem>,
    },
    DocumentCreated {
        result: Result<Box<DriveCreated>, DriveProblem>,
    },
    OwnersNamed {
        result: Result<Vec<DrivePerson>, DriveProblem>,
    },
    Trashed {
        ticket: OpTicket,
        id: DocumentId,
        result: Result<(), DriveProblem>,
    },
    Untrashed {
        id: DocumentId,
        result: Result<Box<DriveDocument>, DriveProblem>,
    },
    Restored {
        id: DocumentId,
        result: Result<Box<EditOutcome>, DriveProblem>,
    },
    Copied {
        id: DocumentId,
        result: Result<Box<DriveCreated>, DriveProblem>,
    },
    Transferred {
        id: DocumentId,
        result: Result<Box<DriveDocument>, DriveProblem>,
    },
    PublicLinks {
        id: DocumentId,
        result: Result<Vec<DrivePublicLink>, DriveProblem>,
    },
    LinkMade {
        id: DocumentId,
        result: Result<Box<DrivePublicLinkMade>, DriveProblem>,
    },
    LinkRevoked {
        id: DocumentId,
        link: PublicLinkId,
        result: Result<(), DriveProblem>,
    },
    Invites {
        id: DocumentId,
        result: Result<Vec<DriveInvite>, DriveProblem>,
    },
    InviteMade {
        id: DocumentId,
        result: Result<Box<DriveInviteMade>, DriveProblem>,
    },
    InviteRevoked {
        id: DocumentId,
        invite: DocumentInviteId,
        result: Result<(), DriveProblem>,
    },
    Grants {
        id: DocumentId,
        result: Result<Vec<DriveGrant>, DriveProblem>,
    },
    PeopleFound {
        query: String,
        result: Result<Vec<DrivePerson>, DriveProblem>,
    },
    People {
        result: Result<Vec<DrivePerson>, DriveProblem>,
    },
    Comments {
        id: DocumentId,
        result: Result<Vec<DriveComment>, DriveProblem>,
    },
    Replied {
        id: DocumentId,
        result: Result<Box<DriveComment>, DriveProblem>,
    },
    Commented {
        id: DocumentId,
        result: Result<Box<DriveComment>, DriveProblem>,
    },
    Shared {
        id: DocumentId,
        result: Result<(), DriveProblem>,
    },
    Revoked {
        id: DocumentId,
        grant: String,
        result: Result<(), DriveProblem>,
    },
    Resolved {
        ticket: OpTicket,
        id: DocumentId,
        comment: DocumentCommentId,
        result: Result<Box<DriveComment>, DriveProblem>,
    },
    Reopened {
        ticket: OpTicket,
        id: DocumentId,
        comment: DocumentCommentId,
        result: Result<Box<DriveComment>, DriveProblem>,
    },
    Thumbnail {
        id: DocumentId,
        size: ThumbnailSize,
        result: Result<Box<DriveThumbnail>, DriveProblem>,
    },
    UploadProgress {
        ticket: UploadTicket,
        progress: UploadProgress,
    },
    Uploaded {
        ticket: UploadTicket,
        result: Result<Box<DriveCreated>, UploadFault>,
    },
}
