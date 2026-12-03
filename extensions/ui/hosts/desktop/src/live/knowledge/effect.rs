//! What the Brain destination asks the instance's knowledge base, what comes
//! back, and why a call did not go through, as the page names it.
//!
//! A [`KnowledgeCall`] is one client call (two where a rename reads the
//! variant it renames, or a refused save reads who saved first); the host's
//! own file dialog and the download written to disk ride beside them.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use systemprompt_identifiers::{KnowledgeAssetId, KnowledgeDocumentId};
use systemprompt_knowledge_entry::client::KnowledgeClientError;
use systemprompt_models::knowledge::exchange::{
    KnowledgeAnswer, KnowledgeAssetView, KnowledgeConsole, KnowledgeCreate, KnowledgeDocumentRead,
    KnowledgePerson, KnowledgeQuestion, KnowledgeSave, KnowledgeSearchQuery,
    KnowledgeSearchResults, KnowledgeTarget, KnowledgeTree,
};
use systemprompt_models::knowledge::{
    KnowledgeAccessPanel, KnowledgeDocumentMove, KnowledgeGrantChange, KnowledgeInheritChange,
    KnowledgeRevision, KnowledgeSpace, KnowledgeVariant, NewKnowledgeSpace,
};

use super::stream::StreamStop;
use super::words::KnowledgeHostWords as W;

/// One call to the knowledge client.
#[derive(Debug, Clone)]
pub enum KnowledgeCall {
    Tree,
    Create {
        ticket: u64,
        create: Box<KnowledgeCreate>,
    },
    Rename {
        ticket: u64,
        document: KnowledgeDocumentId,
        lang: String,
        title: String,
    },
    Move {
        ticket: u64,
        document: KnowledgeDocumentId,
        to: KnowledgeDocumentMove,
    },
    Trash {
        ticket: u64,
        document: KnowledgeDocumentId,
    },
    Restore {
        ticket: u64,
        document: KnowledgeDocumentId,
    },
    Read {
        document: KnowledgeDocumentId,
        lang: Option<String>,
    },
    Save {
        document: KnowledgeDocumentId,
        lang: String,
        save: Box<KnowledgeSave>,
    },
    Access(KnowledgeTarget),
    Grants {
        target: KnowledgeTarget,
        grants: Vec<KnowledgeGrantChange>,
    },
    Inherit {
        document: KnowledgeDocumentId,
        change: KnowledgeInheritChange,
    },
    People(String),
    Search(Box<KnowledgeSearchQuery>),
    Answer(Box<KnowledgeQuestion>),
    Upload {
        document: KnowledgeDocumentId,
        path: PathBuf,
    },
    // Why: the admin console's figures, answered only to a manager.
    Console,
    CreateSpace(Box<NewKnowledgeSpace>),
}

/// What the Brain destination asks of the services.
#[derive(Debug, Clone)]
pub enum KnowledgeEffect {
    Call(KnowledgeCall),
    // Why: the system's file dialog, for files to add to the open document.
    ChooseFiles,
    // Why: a file streamed to the downloads folder and opened, stopped
    // between slices when `cancel` is set.
    Stream {
        ticket: u64,
        asset: KnowledgeAssetId,
        name: String,
        cancel: Arc<AtomicBool>,
    },
    // Why: the tree read again after `after` while the page shows; `round`
    // drops a superseded wait.
    Follow {
        round: u64,
        after: Duration,
    },
}

/// Why a knowledge call did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum KnowledgeProblem {
    #[error("no instance is signed in")]
    SignedOut,
    #[error("the instance could not be reached")]
    Offline,
    #[error("the reader may not do this")]
    Denied,
    #[error("the document is not there")]
    NotFound,
    #[error("the variant moved on")]
    Conflict,
    #[error("the instance refused the input")]
    Invalid,
    #[error("the document cannot move there")]
    InvalidMove,
    #[error("the file was refused")]
    AssetRefused,
    #[error("the file is too large")]
    TooLarge,
    #[error("search is unavailable")]
    SearchUnavailable,
    #[error("answers are unavailable")]
    AnswerUnavailable,
    #[error("the file could not be read")]
    Unreadable,
    #[error("the instance answered something unexpected")]
    Failed,
}

impl KnowledgeProblem {
    #[must_use]
    pub const fn words(self) -> W {
        match self {
            Self::SignedOut => W::SignedOut,
            Self::Offline => W::Offline,
            Self::Denied => W::Denied,
            Self::NotFound => W::NotFound,
            Self::Conflict => W::Conflict,
            Self::Invalid => W::Invalid,
            Self::InvalidMove => W::InvalidMove,
            Self::AssetRefused => W::AssetRefused,
            Self::TooLarge => W::TooLarge,
            Self::SearchUnavailable => W::SearchUnavailable,
            Self::AnswerUnavailable => W::AnswerUnavailable,
            Self::Unreadable => W::Unreadable,
            Self::Failed => W::Failed,
        }
    }

    fn of_key(key: &str) -> Option<Self> {
        Some(match key {
            "knowledge_forbidden" => Self::Denied,
            "knowledge_not_found" => Self::NotFound,
            "invalid_input" | "invalid_property" | "empty_query" => Self::Invalid,
            "revision_conflict" => Self::Conflict,
            "invalid_move" => Self::InvalidMove,
            "asset_refused" => Self::AssetRefused,
            "too_large" => Self::TooLarge,
            "search_unavailable" => Self::SearchUnavailable,
            "answer_unavailable" => Self::AnswerUnavailable,
            _ => return None,
        })
    }

    const fn of_status(status: u16) -> Self {
        match status {
            401 | 403 => Self::Denied,
            404 => Self::NotFound,
            409 => Self::Conflict,
            413 => Self::TooLarge,
            _ => Self::Failed,
        }
    }
}

impl From<&KnowledgeClientError> for KnowledgeProblem {
    fn from(error: &KnowledgeClientError) -> Self {
        match error {
            KnowledgeClientError::Transport(_) => Self::Offline,
            KnowledgeClientError::RevisionConflict(_) => Self::Conflict,
            // Why: a name already taken beside it is an input the person corrects.
            KnowledgeClientError::Input(_)
            | KnowledgeClientError::Id(_)
            | KnowledgeClientError::SlugTaken { .. } => Self::Invalid,
            KnowledgeClientError::Url(_) | KnowledgeClientError::Undecodable(_) => Self::Failed,
            KnowledgeClientError::Refused { status, key, .. } => key
                .as_deref()
                .and_then(Self::of_key)
                .unwrap_or_else(|| Self::of_status(*status)),
        }
    }
}

/// A document as the page reads it: the document with its variant, and its
/// files.
#[derive(Debug, Clone)]
pub struct DocumentRead {
    pub read: KnowledgeDocumentRead,
    pub assets: Vec<KnowledgeAssetView>,
}

/// What the knowledge base answered.
#[derive(Debug, Clone)]
pub enum KnowledgeEvent {
    Tree(Result<Box<KnowledgeTree>, KnowledgeProblem>),
    Created {
        ticket: u64,
        result: Result<Box<KnowledgeDocumentRead>, KnowledgeProblem>,
    },
    // Why: a rename, move, trash or restore the tree drew before it was sent.
    Changed {
        ticket: u64,
        result: Result<(), KnowledgeProblem>,
    },
    Read {
        document: KnowledgeDocumentId,
        result: Result<Box<DocumentRead>, KnowledgeProblem>,
    },
    Saved {
        document: KnowledgeDocumentId,
        result: Result<Box<KnowledgeVariant>, KnowledgeProblem>,
    },
    // Why: the save was refused because the variant moved on; `theirs` is
    // the revision that moved it, when the instance listed it.
    Conflict {
        document: KnowledgeDocumentId,
        current: i32,
        theirs: Option<Box<KnowledgeRevision>>,
    },
    Access {
        target: KnowledgeTarget,
        changed: bool,
        result: Result<Box<KnowledgeAccessPanel>, KnowledgeProblem>,
    },
    People(Result<Vec<KnowledgePerson>, KnowledgeProblem>),
    Searched(Result<Box<KnowledgeSearchResults>, KnowledgeProblem>),
    Answered(Result<Box<KnowledgeAnswer>, KnowledgeProblem>),
    Uploaded {
        document: KnowledgeDocumentId,
        result: Result<Box<KnowledgeAssetView>, KnowledgeProblem>,
    },
    Progress {
        ticket: u64,
        received: u64,
        total: Option<u64>,
    },
    Streamed {
        ticket: u64,
        result: Result<PathBuf, StreamStop>,
    },
    Console(Result<KnowledgeConsole, KnowledgeProblem>),
    SpaceCreated(Result<Box<KnowledgeSpace>, KnowledgeProblem>),
    FollowDue(u64),
    FilesChosen(Vec<PathBuf>),
}
