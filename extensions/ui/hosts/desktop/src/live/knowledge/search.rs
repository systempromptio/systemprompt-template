//! The search beside the tree: the query sent as words or as a question,
//! the filters by space and language, the results and the answer card
//! drawn as the views' search, and a result or a citation opened.

use systemprompt_knowledge_wire::KnowledgeSpaceId;
use systemprompt_knowledge_wire::exchange::{
    KnowledgeAnswer, KnowledgeQuestion, KnowledgeSearchHit, KnowledgeSearchMode,
    KnowledgeSearchQuery, KnowledgeSearchResults,
};
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::knowledge::KnowledgeRead;
use systemprompt_ui_views::knowledge::search::{
    DocAnswer, DocCitation, DocHit, DocResults, DocSearch, DocSearchIntent, HitSnippet, SpaceFilter,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::KnowledgeState;
use super::document::open;
use super::effect::{KnowledgeCall, KnowledgeProblem};
use super::tree_intents::send;

/// The search as this window holds it.
#[derive(Debug, Default)]
pub struct SearchDesk {
    pub query: TextEdit,
    pub page: DocSearch,
    pub spaces: Vec<RowRef>,
    pub problem: Option<KnowledgeProblem>,
}

fn space_name(state: &KnowledgeState, id: &KnowledgeSpaceId) -> String {
    state
        .space(id.as_str())
        .map(|s| s.space.name.clone())
        .unwrap_or_default()
}

fn hit(state: &KnowledgeState, h: &KnowledgeSearchHit) -> DocHit {
    DocHit {
        document: RowRef(h.document.as_str().to_owned()),
        title: h.title.clone(),
        space: space_name(state, &h.space),
        lang: h.lang.clone(),
        heading_path: h.heading_path.clone(),
        score: h.score,
        snippet: HitSnippet {
            text: h.snippet.text.clone(),
            marks: h
                .snippet
                .highlights
                .iter()
                .map(|m| (m.start, m.len))
                .collect(),
            cut_before: h.snippet.cut_before,
            cut_after: h.snippet.cut_after,
        },
    }
}

#[must_use]
pub fn search_page(state: &KnowledgeState, locale: Locale) -> DocSearch {
    let desk = &state.search;
    let mut page = desk.page.clone();
    page.locale = locale;
    page.read = match desk.problem {
        None => KnowledgeRead::Ready,
        Some(KnowledgeProblem::Offline) => KnowledgeRead::Offline { saved: None },
        Some(KnowledgeProblem::Denied) => KnowledgeRead::Denied { rule: None },
        Some(problem) => KnowledgeRead::Failed {
            cause: problem.words().text(locale).to_owned(),
        },
    };
    let spaces = state.wire.iter().flat_map(|w| &w.spaces);
    page.filters.spaces = spaces
        .clone()
        .map(|s| {
            let id = RowRef(s.space.id.as_str().to_owned());
            SpaceFilter {
                on: desk.spaces.contains(&id),
                id,
                name: s.space.name.clone(),
            }
        })
        .collect();
    let mut languages: Vec<String> = spaces.flat_map(|s| s.space.langs.clone()).collect();
    languages.sort();
    languages.dedup();
    page.filters.languages = languages;
    page
}

fn chosen(desk: &SearchDesk) -> Vec<KnowledgeSpaceId> {
    desk.spaces
        .iter()
        .filter_map(|r| KnowledgeSpaceId::try_new(r.0.clone()).ok())
        .collect()
}

fn ask(app: &mut LiveApp, question: bool) {
    let desk = &mut app.knowledge.search;
    let text = desk.query.text.trim().to_owned();
    if text.is_empty() {
        return;
    }
    desk.page.query.clone_from(&text);
    desk.problem = None;
    let (spaces, lang) = (chosen(desk), desk.page.filters.language.clone());
    if question {
        desk.page.answer = DocAnswer::Asking;
        let q = KnowledgeQuestion {
            question: text,
            spaces,
            lang,
            max_sources: None,
        };
        send(app, KnowledgeCall::Answer(Box::new(q)));
    } else {
        desk.page.results = DocResults::Searching;
        desk.page.focus = None;
        let q = KnowledgeSearchQuery {
            query: text,
            spaces,
            lang,
            ..KnowledgeSearchQuery::default()
        };
        send(app, KnowledgeCall::Search(Box::new(q)));
    }
}

pub fn search_intent(app: &mut LiveApp, intent: DocSearchIntent) {
    let desk = &mut app.knowledge.search;
    match intent {
        DocSearchIntent::Search | DocSearchIntent::Retry => ask(app, false),
        DocSearchIntent::Ask => ask(app, true),
        DocSearchIntent::Clear => {
            desk.query.clear();
            desk.page = DocSearch::default();
            desk.problem = None;
        },
        DocSearchIntent::Open(row) => open(app, &row.0, None),
        DocSearchIntent::FocusNext => desk.page.focus = desk.page.focus_after(true),
        DocSearchIntent::FocusPrevious => desk.page.focus = desk.page.focus_after(false),
        DocSearchIntent::ToggleFilters => desk.page.filters_open = !desk.page.filters_open,
        DocSearchIntent::ToggleSpace(row) => {
            if desk.spaces.contains(&row) {
                desk.spaces.retain(|r| r != &row);
            } else {
                desk.spaces.push(row);
            }
        },
        DocSearchIntent::AllSpaces => desk.spaces.clear(),
        DocSearchIntent::PickLanguage(row) => desk.page.filters.language = Some(row.0),
        DocSearchIntent::AnyLanguage => desk.page.filters.language = None,
    }
}

pub(super) fn on_searched(
    app: &mut LiveApp,
    result: Result<Box<KnowledgeSearchResults>, KnowledgeProblem>,
) {
    match result {
        Ok(results) => {
            let hits = results
                .hits
                .iter()
                .map(|h| hit(&app.knowledge, h))
                .collect();
            let desk = &mut app.knowledge.search;
            desk.problem = None;
            desk.page.results = DocResults::Ready {
                hits,
                text_only: matches!(results.mode, KnowledgeSearchMode::TextOnly { .. }),
            };
        },
        Err(problem) => {
            let desk = &mut app.knowledge.search;
            desk.problem = Some(problem);
            desk.page.results = DocResults::Idle;
        },
    }
}

pub(super) fn on_answered(
    app: &mut LiveApp,
    result: Result<Box<KnowledgeAnswer>, KnowledgeProblem>,
) {
    let answer = match result.map(|a| *a) {
        Ok(KnowledgeAnswer::Answered {
            text, citations, ..
        }) => DocAnswer::Answered {
            text,
            citations: citations
                .iter()
                .map(|c| DocCitation {
                    number: c.number,
                    document: RowRef(c.hit.document.as_str().to_owned()),
                    title: c.hit.title.clone(),
                    space: space_name(&app.knowledge, &c.hit.space),
                })
                .collect(),
        },
        Ok(KnowledgeAnswer::NotFound { .. }) => DocAnswer::NotFound,
        Err(problem) => DocAnswer::Failed {
            cause: problem.words().text(app.locale).to_owned(),
        },
    };
    app.knowledge.search.page.answer = answer;
}
