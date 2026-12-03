//! What the Drive asks of the instance, one request per client call, and
//! what each one answered.

use systemprompt_drive::UploadProgress;
use systemprompt_drive::client::{
    DriveInvite, DriveInviteMade, DrivePublicLink, DrivePublicLinkMade, DriveThumbnail,
    EditOutcome, InviteRequest, PublicLinkRequest,
};
use systemprompt_identifiers::{
    ContextId, DocumentCommentId, DocumentFolderId, DocumentId, DocumentInviteId,
    DocumentRevisionId, PublicLinkId, UserId,
};
use systemprompt_models::documents::client::{
    DriveAnchor, DriveComment, DriveCreated, DriveDetail, DriveDocument, DriveFolder, DriveGrant,
    DriveListing, DrivePerson, DriveScope, ThumbnailSize,
};

use super::optimism::OpTicket;
use super::upload::{UploadFault, UploadTicket};
use crate::live::destinations::drive::DriveProblem;

/// One Drive client call the host makes.
#[derive(Debug, Clone)]
pub enum DriveRequest {
    // Why: `generation` is the read it answers, so a superseded answer drops.
    List {
        generation: u64,
        scope: DriveScope,
        folder: Option<DocumentFolderId>,
        cursor: Option<String>,
    },
    Search {
        generation: u64,
        text: String,
        scope: DriveScope,
    },
    Open(DocumentId),
    Rename {
        ticket: OpTicket,
        id: DocumentId,
        name: String,
    },
    RenameFolder {
        id: DocumentFolderId,
        name: String,
    },
    Move {
        ticket: OpTicket,
        id: DocumentId,
        to: Option<DocumentFolderId>,
    },
    MoveFolder {
        id: DocumentFolderId,
        to: Option<DocumentFolderId>,
    },
    // Why: the folders directly under one parent (`None` is the Drive's
    // root), read on their own so the browser draws them beside the listing.
    Subfolders(Option<DocumentFolderId>),
    CreateFolder {
        name: String,
        parent: Option<DocumentFolderId>,
    },
    // Why: the names of the people who own the listed documents.
    Owners(Vec<UserId>),
    Trash {
        ticket: OpTicket,
        id: DocumentId,
    },
    Untrash(DocumentId),
    Restore {
        id: DocumentId,
        revision: DocumentRevisionId,
        head: Option<DocumentRevisionId>,
        context: Option<ContextId>,
    },
    Copy {
        id: DocumentId,
        name: Option<String>,
        folder: Option<DocumentFolderId>,
        context: Option<ContextId>,
    },
    Transfer {
        id: DocumentId,
        to: UserId,
    },
    PublicLinks(DocumentId),
    CreatePublicLink {
        id: DocumentId,
        request: PublicLinkRequest,
    },
    RevokePublicLink {
        id: DocumentId,
        link: PublicLinkId,
    },
    Invites(DocumentId),
    CreateInvite {
        id: DocumentId,
        request: InviteRequest,
    },
    RevokeInvite {
        id: DocumentId,
        invite: DocumentInviteId,
    },
    Grants(DocumentId),
    FindPeople {
        query: String,
        document: Option<DocumentId>,
    },
    People {
        users: Vec<UserId>,
        document: Option<DocumentId>,
    },
    Comments(DocumentId),
    Comment {
        id: DocumentId,
        body: String,
        anchor: Option<DriveAnchor>,
        context: Option<ContextId>,
    },
    // Why: a person's level on the document, given or changed, and taken.
    Share {
        id: DocumentId,
        user: UserId,
        level: String,
    },
    Revoke {
        id: DocumentId,
        grant: String,
    },
    Reply {
        id: DocumentId,
        parent: DocumentCommentId,
        body: String,
        context: Option<ContextId>,
    },
    Resolve {
        ticket: OpTicket,
        id: DocumentId,
        comment: DocumentCommentId,
    },
    Reopen {
        ticket: OpTicket,
        id: DocumentId,
        comment: DocumentCommentId,
    },
    Thumbnail {
        id: DocumentId,
        size: ThumbnailSize,
        revision: Option<DocumentRevisionId>,
    },
}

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
