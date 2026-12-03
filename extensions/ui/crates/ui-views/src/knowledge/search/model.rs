//! What the search draws, as the host hands it over: the query the results
//! answer, the results with their snippets and marks, whether the search
//! ran on words alone, the filters by space and language, the result the
//! keyboard is on, and the answer with its citations.

use systemprompt_ui_components::locale::Locale;

use crate::knowledge::model::KnowledgeRead;
use crate::transcript::RowRef;

// Why: the cut marks, typography rather than words, the same in every
// language, as the kit's snippet draws them.
const ELLIPSIS: &str = "\u{2026}";

/// The search as it stands.
#[derive(Debug, Clone, Default)]
pub struct DocSearch {
    pub locale: Locale,
    pub read: KnowledgeRead,
    pub query: String,
    pub results: DocResults,
    pub filters: DocFilters,
    pub filters_open: bool,
    pub focus: Option<usize>,
    pub answer: DocAnswer,
}

impl DocSearch {
    #[must_use]
    pub fn new(read: KnowledgeRead) -> Self {
        Self {
            read,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn hits(&self) -> &[DocHit] {
        match &self.results {
            DocResults::Ready { hits, .. } => hits,
            _ => &[],
        }
    }

    // Why: the result the keyboard moves to; the host stores it as `focus`.
    #[must_use]
    pub fn focus_after(&self, forward: bool) -> Option<usize> {
        let last = self.hits().len().checked_sub(1)?;
        Some(match (self.focus, forward) {
            (None, true) => 0,
            (None, false) => last,
            (Some(at), true) => (at + 1).min(last),
            (Some(at), false) => at.saturating_sub(1),
        })
    }
}

/// Where the results stand: nothing asked yet, a search running, or its
/// hits (none is the refusal).
#[derive(Debug, Clone, PartialEq, Default)]
pub enum DocResults {
    #[default]
    Idle,
    Searching,
    Ready {
        hits: Vec<DocHit>,
        // Why: the meaning arm did not run, so the results are word
        // matches only, and the page says so.
        text_only: bool,
    },
}

/// One result: a passage of a document in one language.
#[derive(Debug, Clone, PartialEq)]
pub struct DocHit {
    pub document: RowRef,
    pub title: String,
    pub space: String,
    pub lang: String,
    pub heading_path: Vec<String>,
    pub score: f64,
    pub snippet: HitSnippet,
}

/// The passage shown under a result, with its marked runs in characters.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HitSnippet {
    pub text: String,
    pub marks: Vec<(usize, usize)>,
    pub cut_before: bool,
    pub cut_after: bool,
}

impl HitSnippet {
    // Why: the marked words as the query the kit's snippet highlights.
    #[must_use]
    pub fn marked(&self) -> String {
        let chars: Vec<char> = self.text.chars().collect();
        let mut words: Vec<String> = Vec::new();
        for &(start, len) in &self.marks {
            let end = start.saturating_add(len).min(chars.len());
            let word: String = chars.get(start..end).unwrap_or_default().iter().collect();
            if !word.trim().is_empty() && !words.contains(&word) {
                words.push(word);
            }
        }
        words.join(" ")
    }

    #[must_use]
    pub fn shown(&self) -> String {
        let mut out = String::new();
        if self.cut_before {
            out.push_str(ELLIPSIS);
        }
        out.push_str(&self.text);
        if self.cut_after {
            out.push_str(ELLIPSIS);
        }
        out
    }
}

/// The search's filters: the spaces it may narrow to and the language.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocFilters {
    pub spaces: Vec<SpaceFilter>,
    pub languages: Vec<String>,
    pub language: Option<String>,
}

impl DocFilters {
    #[must_use]
    pub fn all_spaces(&self) -> bool {
        self.spaces.iter().all(|s| !s.on)
    }
}

/// A space the search can narrow to, and whether it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceFilter {
    pub id: RowRef,
    pub name: String,
    pub on: bool,
}

/// The answer to the query as a question.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DocAnswer {
    #[default]
    None,
    Asking,
    Answered {
        text: String,
        citations: Vec<DocCitation>,
    },
    // Why: no passage the reader may read answers it; the answer card
    // refuses rather than guessing.
    NotFound,
    Failed {
        cause: String,
    },
}

/// A source an answer cites, by its number in the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocCitation {
    pub number: u32,
    pub document: RowRef,
    pub title: String,
    pub space: String,
}
