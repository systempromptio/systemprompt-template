//! The one port a host serves for the Drive: lend the section's state and
//! carry out a request. What it heard back comes in as an answer.

use super::model::{
    Access, Comment, Crumb, DocKind, DriveOpened, DriveScope, Entry, Listing, Revision, Target,
};
use super::problem::DriveProblem;
use super::sharing::{Person, Sharing};
use super::state::{DriveBody, DriveState, Ticket};
use crate::row::RowRef;

/// What the section asks its host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveRequest {
    Read {
        scope: DriveScope,
        folder: Option<RowRef>,
        query: String,
    },
    More,
    // Why: the folders inside one, for the move picker.
    Folders(Option<RowRef>),
    CreateFolder {
        ticket: Ticket,
        name: String,
        parent: Option<RowRef>,
    },
    CreateDocument {
        ticket: Ticket,
        name: String,
        parent: Option<RowRef>,
        kind: DocKind,
    },
    // Why: the host asks its own file picker, then brings the file in.
    Upload {
        parent: Option<RowRef>,
    },
    UploadFiles {
        parent: Option<RowRef>,
        names: Vec<String>,
    },
    CancelUpload(Ticket),
    RetryUpload(Ticket),
    Rename {
        ticket: Ticket,
        target: Target,
        name: String,
    },
    Move {
        ticket: Ticket,
        target: Target,
        to: Option<RowRef>,
    },
    Copy {
        ticket: Ticket,
        id: RowRef,
        name: String,
        to: Option<RowRef>,
    },
    Trash {
        ticket: Ticket,
        target: Target,
    },
    Restore {
        ticket: Ticket,
        id: RowRef,
    },
    Transfer {
        id: RowRef,
        to: RowRef,
    },
    CopyLink(RowRef),
    Download(RowRef),
    Open(RowRef),
    Body {
        id: RowRef,
        kind: DocKind,
        revision: Option<RowRef>,
    },
    Comment {
        id: RowRef,
        body: String,
        anchor: Option<String>,
    },
    Reply {
        id: RowRef,
        parent: RowRef,
        body: String,
    },
    SettleComment {
        id: RowRef,
        comment: RowRef,
        reopen: bool,
    },
    Revisions(RowRef),
    RestoreRevision {
        id: RowRef,
        revision: RowRef,
        head: Option<RowRef>,
    },
    Access(RowRef),
    FindPeople {
        id: RowRef,
        query: String,
    },
    Share {
        id: RowRef,
        person: RowRef,
        level: Access,
    },
    Invite {
        id: RowRef,
        email: String,
        level: Access,
    },
    Revoke {
        id: RowRef,
        grant: RowRef,
    },
    RevokeInvite {
        id: RowRef,
        invite: RowRef,
    },
    CreateLink(RowRef),
    RevokeLink {
        id: RowRef,
        link: RowRef,
    },
    // Why: text for the host's clipboard (a link's address).
    CopyText(String),
}

/// The request a refusal answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveAsked {
    Read,
    More,
    Folders,
    Edit(Ticket),
    Upload(Option<Ticket>),
    UploadCancel(Ticket),
    Download,
    Open,
    Body,
    Comment,
    Reply,
    Settle,
    Revisions,
    RestoreRevision,
    Access,
    People,
    Share,
    CopyText,
}

/// What the host heard back.
#[derive(Debug, Clone)]
pub enum DriveAnswer {
    Listed {
        listing: Listing,
        // Why: a later page of the folder already shown.
        extends: bool,
    },
    Folders {
        parent: Option<RowRef>,
        folders: Vec<Crumb>,
    },
    Kept(Ticket),
    Created {
        ticket: Ticket,
        entry: Box<Entry>,
    },
    Uploading {
        ticket: Ticket,
        name: String,
        total: u64,
    },
    UploadProgress {
        ticket: Ticket,
        sent: u64,
        total: u64,
    },
    Uploaded {
        ticket: Ticket,
        entry: Option<Box<Entry>>,
    },
    Opened(Box<DriveOpened>),
    Body {
        id: RowRef,
        body: DriveBody,
    },
    Comments {
        id: RowRef,
        comments: Vec<Comment>,
    },
    Commented,
    Replied,
    // Why: the others with the document open now, by name.
    Presence {
        id: RowRef,
        editors: Vec<String>,
    },
    Revisions {
        id: RowRef,
        revisions: Vec<Revision>,
    },
    // Why: `proposed` when the restore waits for a person's review.
    RevisionRestored {
        id: RowRef,
        proposed: bool,
    },
    Access {
        id: RowRef,
        sharing: Box<Sharing>,
    },
    People {
        query: String,
        found: Vec<Person>,
    },
    Shared,
    LinkMade(String),
    Refused {
        asked: DriveAsked,
        problem: DriveProblem,
    },
}

/// What a host does for the Drive: lend the state and carry out a request.
///
/// A host may answer from inside `request` (what it already holds, or a
/// refusal), so the reducer never touches the state a request concerns after
/// asking it.
pub trait DrivePort {
    fn drive(&mut self) -> &mut DriveState;
    fn request(&mut self, request: DriveRequest);
}
