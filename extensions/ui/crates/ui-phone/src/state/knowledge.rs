//! The phone's knowledge base: the spaces as a drill-down list, a search
//! with its answer card, and one document to read in one of its languages.
//!
//! A press queues a [`PhoneKnowledgeIntent`]; the client answers through
//! the `knowledge_*` methods with core's knowledge wire types.

use systemprompt_models::knowledge::exchange::{
    KnowledgeAnswer, KnowledgeDocumentRead, KnowledgeSearchMode, KnowledgeSearchResults,
    KnowledgeTree,
};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::PhoneState;

/// A request the knowledge pages queue for the client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhoneKnowledgeIntent {
    Tree,
    Open {
        document: String,
        lang: Option<String>,
    },
    Search(String),
    Ask(String),
}

/// Which knowledge call an answer is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneKnowledgeCall {
    Tree,
    Open,
    Search,
    Ask,
}

/// Where one knowledge reading stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PhoneKnowledgeLoad {
    #[default]
    Idle,
    Loading,
    Ready,
    Failed(String),
    // Why: the phone's client has no call for it; the page says so.
    NotOffered,
}

/// One document of a space, placed under its parent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneKnowledgeNode {
    pub id: String,
    pub parent: Option<String>,
    pub title: String,
}

/// One space and its documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneKnowledgeSpace {
    pub id: String,
    pub name: String,
    pub nodes: Vec<PhoneKnowledgeNode>,
}

/// One search hit, its snippet in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneKnowledgeHit {
    pub document: String,
    pub title: String,
    pub snippet: String,
}

/// The answer card under the search.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PhoneKnowledgeAnswer {
    #[default]
    None,
    Asking,
    Answered {
        text: String,
        sources: Vec<(u32, PhoneKnowledgeHit)>,
    },
    NotFound,
    Failed(String),
    NotOffered,
}

/// The document open in the reader.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PhoneKnowledgePage {
    pub id: Option<String>,
    pub title: String,
    pub lang: String,
    pub langs: Vec<String>,
    pub paragraphs: Vec<String>,
    pub load: PhoneKnowledgeLoad,
}

/// Everything the knowledge pages draw.
#[derive(Debug, Clone, Default)]
pub struct PhoneKnowledgeState {
    pub load: PhoneKnowledgeLoad,
    pub spaces: Vec<PhoneKnowledgeSpace>,
    // Why: the drill-down path: a space id first, then document ids.
    pub trail: Vec<String>,
    pub query: TextEdit,
    pub searched: PhoneKnowledgeLoad,
    pub hits: Vec<PhoneKnowledgeHit>,
    pub text_only: bool,
    pub answer: PhoneKnowledgeAnswer,
    pub page: PhoneKnowledgePage,
    pub outbox: Vec<PhoneKnowledgeIntent>,
}

fn hit(hit: &systemprompt_models::knowledge::exchange::KnowledgeSearchHit) -> PhoneKnowledgeHit {
    PhoneKnowledgeHit {
        document: hit.document.as_str().to_owned(),
        title: hit.title.clone(),
        snippet: hit.snippet.text.clone(),
    }
}

impl PhoneState {
    pub fn knowledge_tree(&mut self, tree: &KnowledgeTree) {
        let kb = &mut self.knowledge;
        kb.spaces = tree
            .spaces
            .iter()
            .map(|space| PhoneKnowledgeSpace {
                id: space.space.id.as_str().to_owned(),
                name: space.space.name.clone(),
                nodes: space
                    .documents
                    .iter()
                    .map(|entry| PhoneKnowledgeNode {
                        id: entry.document.id.as_str().to_owned(),
                        parent: entry
                            .document
                            .parent
                            .as_ref()
                            .map(|p| p.as_str().to_owned()),
                        title: entry.title.clone(),
                    })
                    .collect(),
            })
            .collect();
        kb.trail.retain(|id| {
            kb.spaces
                .iter()
                .any(|s| &s.id == id || s.nodes.iter().any(|n| &n.id == id))
        });
        kb.load = PhoneKnowledgeLoad::Ready;
    }

    pub fn knowledge_read(&mut self, read: &KnowledgeDocumentRead) {
        let page = &mut self.knowledge.page;
        if page.id.as_deref() != Some(read.document.id.as_str()) {
            return;
        }
        page.title.clone_from(&read.variant.title);
        page.lang.clone_from(&read.variant.lang);
        page.langs = read.variants.iter().map(|v| v.lang.clone()).collect();
        page.paragraphs = read
            .variant
            .body
            .split("\n\n")
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect();
        page.load = PhoneKnowledgeLoad::Ready;
    }

    pub fn knowledge_found(&mut self, results: &KnowledgeSearchResults) {
        let kb = &mut self.knowledge;
        kb.hits = results.hits.iter().map(hit).collect();
        kb.text_only = matches!(results.mode, KnowledgeSearchMode::TextOnly { .. });
        kb.searched = PhoneKnowledgeLoad::Ready;
    }

    pub fn knowledge_answered(&mut self, answer: &KnowledgeAnswer) {
        self.knowledge.answer = match answer {
            KnowledgeAnswer::Answered {
                text, citations, ..
            } => PhoneKnowledgeAnswer::Answered {
                text: text.clone(),
                sources: citations.iter().map(|c| (c.number, hit(&c.hit))).collect(),
            },
            KnowledgeAnswer::NotFound { .. } => PhoneKnowledgeAnswer::NotFound,
        };
    }

    // Why: a call that failed (Some) or that the client has no call for (None).
    pub fn knowledge_refused(&mut self, call: PhoneKnowledgeCall, why: Option<String>) {
        let load = why
            .clone()
            .map_or(PhoneKnowledgeLoad::NotOffered, PhoneKnowledgeLoad::Failed);
        let kb = &mut self.knowledge;
        match call {
            PhoneKnowledgeCall::Tree => kb.load = load,
            PhoneKnowledgeCall::Open => kb.page.load = load,
            PhoneKnowledgeCall::Search => kb.searched = load,
            PhoneKnowledgeCall::Ask => {
                kb.answer = why.map_or(
                    PhoneKnowledgeAnswer::NotOffered,
                    PhoneKnowledgeAnswer::Failed,
                );
            },
        }
    }
}
