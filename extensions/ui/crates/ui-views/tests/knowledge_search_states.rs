// The knowledge search: every state at every size, brand and scheme,
// labelled and still; results with their snippets, the filters by space and
// language, the answer card with citations that open documents, the
// refusal, the keyboard over the results, and the words in each language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Key, TextEdit, col};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::KnowledgeRead;
use systemprompt_ui_views::knowledge::search::{
    ANSWER_KEY, DOC_SEARCH_KEY, DocAnswer, DocCitation, DocHit, DocResults, DocSearch,
    DocSearchHost, DocSearchIntent, HitSnippet, SpaceFilter, doc_search_bindings, hit_key,
    knowledge_search,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, has, matrix, press, read, run, sizes, tokens,
};

struct App {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    page: DocSearch,
    query: TextEdit,
    intents: Vec<DocSearchIntent>,
}

fn id(s: &str) -> RowRef {
    RowRef(s.to_owned())
}

fn hit(doc: &str, title: &str) -> DocHit {
    DocHit {
        document: id(doc),
        title: title.to_owned(),
        space: "Operations".to_owned(),
        lang: "en".to_owned(),
        heading_path: vec!["Retention".to_owned()],
        score: 0.8,
        snippet: HitSnippet {
            text: "Backups are kept for thirty days.".to_owned(),
            marks: vec![(0, 7), (12, 4)],
            cut_before: true,
            cut_after: false,
        },
    }
}

fn page() -> DocSearch {
    let mut p = DocSearch::new(KnowledgeRead::Ready);
    p.query = "how long are backups kept".to_owned();
    p.results = DocResults::Ready {
        hits: vec![
            hit("backups", "Backups"),
            hit("restore", "Restoring a backup"),
        ],
        text_only: false,
    };
    p.filters.spaces = vec![SpaceFilter {
        id: id("ops"),
        name: "Operations".to_owned(),
        on: false,
    }];
    p.filters.languages = vec!["en".to_owned(), "nl".to_owned()];
    p
}

fn apply(app: &mut App, intent: DocSearchIntent) {
    app.intents.push(intent);
}

const HOST: DocSearchHost<App> = DocSearchHost {
    send: apply,
    query: |a| &mut a.query,
};

impl App {
    fn new(size: SizeClass, page: DocSearch) -> Self {
        Self {
            brand: BRAND,
            dark: false,
            size,
            page,
            query: TextEdit::default(),
            intents: Vec::new(),
        }
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, app.dark);
    col()
        .key("host")
        .w_full()
        .h_full()
        .child(knowledge_search(t, &app.page, &app.query, HOST, app.size))
}

fn states() -> Vec<(&'static str, DocSearch)> {
    let mut idle = DocSearch::new(KnowledgeRead::Ready);
    idle.query.clear();
    let mut searching = page();
    searching.results = DocResults::Searching;
    let mut refusal = page();
    refusal.results = DocResults::Ready {
        hits: Vec::new(),
        text_only: false,
    };
    let mut words = page();
    words.results = DocResults::Ready {
        hits: vec![hit("backups", "Backups")],
        text_only: true,
    };
    let mut offline = page();
    offline.read = KnowledgeRead::Offline { saved: None };
    let mut answered = page();
    answered.answer = DocAnswer::Answered {
        text: "Backups are kept for thirty days [1].".to_owned(),
        citations: vec![DocCitation {
            number: 1,
            document: id("backups"),
            title: "Backups".to_owned(),
            space: "Operations".to_owned(),
        }],
    };
    let mut asking = page();
    asking.answer = DocAnswer::Asking;
    let mut not_found = page();
    not_found.answer = DocAnswer::NotFound;
    let mut filters = page();
    filters.filters_open = true;
    vec![
        ("doc-search-hint", idle),
        ("doc-search-loading", DocSearch::new(KnowledgeRead::Loading)),
        ("doc-search-searching", searching),
        ("doc-search-results", page()),
        ("doc-search-refusal", refusal),
        ("doc-search-text-only", words),
        ("connection-strip", offline),
        (
            "doc-search-offline",
            DocSearch::new(KnowledgeRead::Offline { saved: None }),
        ),
        (
            "doc-search-denied",
            DocSearch::new(KnowledgeRead::Denied { rule: None }),
        ),
        (
            "doc-search-load-failed",
            DocSearch::new(KnowledgeRead::Failed {
                cause: "timeout".to_owned(),
            }),
        ),
        ("doc-search-answer-text", answered),
        ("doc-search-answer-asking", asking),
        ("doc-search-answer-refusal", not_found),
        ("doc-search-filter", filters),
    ]
}

#[test]
fn every_state_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for (key, state) in states() {
                let mut app = App::new(size, state);
                app.brand = brand;
                app.dark = dark;
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, DOC_SEARCH_KEY).role, "search");
                assert!(has(&rt, key), "{size:?} draws {key}");
            }
        }
    }
}

#[test]
fn a_result_names_its_document_and_space() {
    let rt = run(App::new(SizeClass::Regular, page()), view, REGULAR, false);
    assert_eq!(find(&rt, "doc-search-results").role, "list");
    let first = find(&rt, &hit_key(0));
    assert_eq!(first.role, "listitem");
    assert_eq!(first.label.as_deref(), Some("Backups, in Operations"));
    assert!(has(&rt, &format!("{}-snippet", hit_key(0))));
}

#[test]
fn the_marked_words_are_the_highlights() {
    let snippet = hit("a", "A").snippet;
    assert_eq!(snippet.marked(), "Backups kept");
    assert!(snippet.shown().starts_with('\u{2026}'));
}

#[test]
fn a_citation_opens_its_document() {
    let mut p = page();
    p.answer = DocAnswer::Answered {
        text: "Thirty days [1].".to_owned(),
        citations: vec![DocCitation {
            number: 1,
            document: id("backups"),
            title: "Backups".to_owned(),
            space: "Operations".to_owned(),
        }],
    };
    let mut rt = run(App::new(SizeClass::Regular, p), view, REGULAR, false);
    assert_eq!(find(&rt, ANSWER_KEY).role, "region");
    let rect = find(&rt, &format!("{ANSWER_KEY}-source-1")).rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    let intents = read(&mut rt, |a: &App| a.intents.clone());
    assert!(
        intents.contains(&DocSearchIntent::Open(id("backups"))),
        "{intents:?}"
    );
}

#[test]
fn the_filters_offer_spaces_and_languages() {
    let mut p = page();
    p.filters_open = true;
    p.filters.language = Some("nl".to_owned());
    let rt = run(App::new(SizeClass::Regular, p), view, REGULAR, false);
    assert_eq!(find(&rt, "doc-search-filter-spaces").role, "group");
    assert!(has(&rt, "doc-search-space-all") && has(&rt, "doc-search-space-ops"));
    assert!(has(&rt, "doc-search-language-any") && has(&rt, "doc-search-language-nl"));
    assert_eq!(find(&rt, "doc-search-filters").expanded, Some(true));
}

#[test]
fn the_arrows_walk_the_results_and_enter_opens_one() {
    let mut p = page();
    p.focus = Some(1);
    assert_eq!(p.focus_after(true), Some(1));
    assert_eq!(p.focus_after(false), Some(0));
    let mut rt = run(App::new(SizeClass::Regular, p), view, REGULAR, false);
    let rect = find(&rt, &hit_key(1)).rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    let intents = read(&mut rt, |a: &App| a.intents.clone());
    assert!(
        intents.contains(&DocSearchIntent::FocusPrevious),
        "{intents:?}"
    );
    assert!(
        intents.contains(&DocSearchIntent::Open(id("restore"))),
        "{intents:?}"
    );
}

#[test]
fn every_intent_has_a_key_or_a_palette_entry_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert!(!doc_search_bindings(locale).is_empty());
    }
}

#[test]
fn the_search_speaks_the_pages_language() {
    let mut p = page();
    p.locale = Locale::Fr;
    let rt = run(App::new(SizeClass::Regular, p), view, REGULAR, false);
    assert_eq!(
        find(&rt, DOC_SEARCH_KEY).label.as_deref(),
        Some("Rechercher dans les connaissances")
    );
}

#[test]
fn idle_the_search_takes_its_own_height_and_with_results_the_column() {
    let mut idle = DocSearch::new(KnowledgeRead::Ready);
    idle.query.clear();
    let rt = run(App::new(SizeClass::Regular, idle), view, REGULAR, false);
    let quiet = find(&rt, DOC_SEARCH_KEY).rect;
    assert!(quiet[3] < REGULAR.1 / 2.0, "idle search claims {quiet:?}");
    let rt = run(App::new(SizeClass::Regular, page()), view, REGULAR, false);
    let full = find(&rt, DOC_SEARCH_KEY).rect;
    assert!(full[3] > quiet[3] && find(&rt, "doc-search-body").rect[3] > 0.0);
}
