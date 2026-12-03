//! Search and answers of [`super::FakeKnowledge`]: words of titles and
//! bodies, on text alone.

use crate::exchange::{
    KnowledgeAnswer, KnowledgeCitation, KnowledgeSearchHit, KnowledgeSearchMode,
    KnowledgeSearchQuery, KnowledgeSearchResults, KnowledgeSnippet, KnowledgeTextOnly,
};

use super::store::FakeStore;

const SNIPPET_CHARS: usize = 240;
const DEFAULT_LIMIT: usize = 10;

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().count() >= 2)
        .map(str::to_lowercase)
        .collect()
}

pub(super) fn search(store: &FakeStore, query: &KnowledgeSearchQuery) -> KnowledgeSearchResults {
    let wanted = words(&query.query);
    let limit = query
        .limit
        .and_then(|limit| usize::try_from(limit).ok())
        .unwrap_or(DEFAULT_LIMIT);
    let hits = store
        .variants
        .iter()
        .filter_map(|variant| {
            let doc = store
                .documents
                .iter()
                .find(|doc| doc.id == variant.document)?;
            let in_space = query.spaces.is_empty() || query.spaces.contains(&doc.space);
            let held = words(&format!("{} {}", variant.title, variant.body));
            let matched = wanted.iter().filter(|word| held.contains(word)).count();
            (doc.trashed_at.is_none() && in_space && matched > 0).then(|| KnowledgeSearchHit {
                document: doc.id.clone(),
                space: doc.space.clone(),
                lang: variant.lang.clone(),
                title: variant.title.clone(),
                heading_path: Vec::new(),
                score: f64::from(u32::try_from(matched).unwrap_or(u32::MAX)),
                snippet: KnowledgeSnippet {
                    text: variant.body.chars().take(SNIPPET_CHARS).collect(),
                    highlights: Vec::new(),
                    cut_before: false,
                    cut_after: variant.body.chars().count() > SNIPPET_CHARS,
                },
            })
        })
        .take(limit)
        .collect();
    KnowledgeSearchResults {
        hits,
        mode: KnowledgeSearchMode::TextOnly {
            why: KnowledgeTextOnly::NoEmbedder,
        },
    }
}

pub(super) fn answer(results: KnowledgeSearchResults) -> KnowledgeAnswer {
    let Some(first) = results.hits.into_iter().next() else {
        return KnowledgeAnswer::NotFound {
            searched: Vec::new(),
        };
    };
    KnowledgeAnswer::Answered {
        text: format!("{} [1]", first.snippet.text),
        citations: vec![KnowledgeCitation {
            number: 1,
            hit: first,
        }],
        request_id: None,
    }
}
