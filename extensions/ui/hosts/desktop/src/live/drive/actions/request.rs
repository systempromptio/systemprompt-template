//! What the Drive asks of the instance, one request per client call; each
//! one's answer is a [`DriveAnswer`](super::answer::DriveAnswer).

use systemprompt_drive::client::{InviteRequest, PublicLinkRequest};
use systemprompt_identifiers::{
    ContextId, DocumentCommentId, DocumentFolderId, DocumentId, DocumentInviteId,
    DocumentRevisionId, PublicLinkId, UserId,
};
use systemprompt_models::documents::client::{DriveAnchor, DriveScope, ThumbnailSize};

use super::optimism::OpTicket;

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
    CreateDocument {
        name: String,
        template: String,
        folder: Option<DocumentFolderId>,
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

impl DriveRequest {
    // Why: what the instance answers only for a person (sharing, renaming,
    // moving, trashing and restoring, a new folder, a transfer), so the host
    // asks with the person's session when it holds one.
    #[must_use]
    pub const fn is_person_act(&self) -> bool {
        matches!(
            self,
            Self::Rename { .. }
                | Self::RenameFolder { .. }
                | Self::Move { .. }
                | Self::MoveFolder { .. }
                | Self::CreateFolder { .. }
                | Self::CreateDocument { .. }
                | Self::Trash { .. }
                | Self::Untrash(_)
                | Self::Transfer { .. }
                | Self::PublicLinks(_)
                | Self::CreatePublicLink { .. }
                | Self::RevokePublicLink { .. }
                | Self::Invites(_)
                | Self::CreateInvite { .. }
                | Self::RevokeInvite { .. }
                | Self::Grants(_)
                | Self::Share { .. }
                | Self::Revoke { .. }
        )
    }
}
