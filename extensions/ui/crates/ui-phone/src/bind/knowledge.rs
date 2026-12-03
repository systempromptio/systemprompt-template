//! The knowledge client's replies as the answers the knowledge section
//! hears: the tree as spaces of pages, a document as the page read, hits
//! and an answer in plain words, and a failed call as the problem the page
//! says.

use systemprompt_knowledge_wire::KnowledgeLevel;
use systemprompt_knowledge_wire::client::KnowledgeClientError;
use systemprompt_knowledge_wire::exchange::{
    KnowledgeAnswer as Answered, KnowledgeDocumentRead, KnowledgeSearchHit, KnowledgeSearchMode,
    KnowledgeSearchResults, KnowledgeTree,
};
use systemprompt_ui_sections::knowledge::{
    KnowledgeAnswer, KnowledgeProblem, PageNode, PageRead, Reply, SearchHit, SpaceRow,
};
use systemprompt_ui_sections::row::RowRef;

const UNAUTHORIZED: u16 = 401;
const FORBIDDEN: u16 = 403;
const NOT_FOUND: u16 = 404;
const SEARCH_UNAVAILABLE: &str = "search_unavailable";

fn writes(level: KnowledgeLevel) -> bool {
    level >= KnowledgeLevel::Write
}

#[must_use]
pub fn spaces(tree: &KnowledgeTree) -> Vec<SpaceRow> {
    tree.spaces
        .iter()
        .map(|space| SpaceRow {
            id: RowRef(space.space.id.as_str().to_owned()),
            name: space.space.name.clone(),
            may_write: space.level.is_some_and(writes),
            nodes: space
                .documents
                .iter()
                .map(|entry| PageNode {
                    id: RowRef(entry.document.id.as_str().to_owned()),
                    parent: entry
                        .document
                        .parent
                        .as_ref()
                        .map(|parent| RowRef(parent.as_str().to_owned())),
                    title: entry.title.clone(),
                })
                .collect(),
        })
        .collect()
}

#[must_use]
pub fn page(read: &KnowledgeDocumentRead) -> PageRead {
    PageRead {
        id: RowRef(read.document.id.as_str().to_owned()),
        title: read.variant.title.clone(),
        lang: read.variant.lang.clone(),
        langs: read.variants.iter().map(|v| v.lang.clone()).collect(),
        body: read.variant.body.clone(),
        revision: u32::try_from(read.variant.revision).unwrap_or_default(),
        may_write: writes(read.level),
    }
}

fn hit(hit: &KnowledgeSearchHit) -> SearchHit {
    SearchHit {
        document: RowRef(hit.document.as_str().to_owned()),
        title: hit.title.clone(),
        snippet: hit.snippet.text.clone(),
    }
}

#[must_use]
pub fn found(results: &KnowledgeSearchResults) -> KnowledgeAnswer {
    KnowledgeAnswer::Found {
        hits: results.hits.iter().map(hit).collect(),
        text_only: matches!(results.mode, KnowledgeSearchMode::TextOnly { .. }),
    }
}

#[must_use]
pub fn reply(answer: &Answered) -> Reply {
    match answer {
        Answered::Answered {
            text, citations, ..
        } => Reply::Answered {
            text: text.clone(),
            sources: citations.iter().map(|c| (c.number, hit(&c.hit))).collect(),
        },
        Answered::NotFound { .. } => Reply::NotFound,
    }
}

#[must_use]
pub fn problem(error: &KnowledgeClientError) -> KnowledgeProblem {
    match error {
        KnowledgeClientError::Transport(_) => KnowledgeProblem::Unreachable,
        KnowledgeClientError::Url(_) | KnowledgeClientError::Undecodable(_) => {
            KnowledgeProblem::Unexpected
        },
        KnowledgeClientError::Input(_) | KnowledgeClientError::Id(_) => KnowledgeProblem::Invalid,
        KnowledgeClientError::RevisionConflict(_) => KnowledgeProblem::Conflict,
        KnowledgeClientError::SlugTaken { .. } => KnowledgeProblem::Taken,
        KnowledgeClientError::Refused { status, key, .. } => match (*status, key.as_deref()) {
            (_, Some(SEARCH_UNAVAILABLE)) => KnowledgeProblem::SearchOff,
            (UNAUTHORIZED, _) => KnowledgeProblem::SignIn,
            (FORBIDDEN, _) => KnowledgeProblem::Forbidden,
            (NOT_FOUND, _) => KnowledgeProblem::NotFound,
            (400..=499, _) => KnowledgeProblem::Invalid,
            _ => KnowledgeProblem::Unexpected,
        },
    }
}
