// The knowledge base on the phone: the way in from Documents, the tree as a
// drill-down list, the search with its answer card, the reader with its
// language switch, and every call the phone's client has no answer for.

use systemprompt_models::knowledge::exchange::{
    KnowledgeAnswer, KnowledgeSearchMode, KnowledgeSearchResults, KnowledgeTextOnly,
};
use systemprompt_ui_phone::components::theme::rune::{Key, KeyEvent, TextEdit};
use systemprompt_ui_phone::live::{KnowledgeUpdate, Update};
use systemprompt_ui_phone::model::ListPhase;
use systemprompt_ui_phone::state::knowledge::{
    PhoneKnowledgeAnswer, PhoneKnowledgeCall, PhoneKnowledgeHit, PhoneKnowledgeIntent,
    PhoneKnowledgeLoad, PhoneKnowledgeNode, PhoneKnowledgeSpace,
};
use systemprompt_ui_phone::{Intent, PhoneState, Screen, bind};

use crate::support::{COMPACT, find, has, run, settle, signed_in, tap, words};

fn node(id: &str, parent: Option<&str>, title: &str) -> PhoneKnowledgeNode {
    PhoneKnowledgeNode {
        id: id.to_owned(),
        parent: parent.map(str::to_owned),
        title: title.to_owned(),
    }
}

fn with_tree(state: &mut PhoneState) {
    state.routes.reset(Screen::Documents);
    state.routes.push(Screen::Knowledge);
    state.knowledge.load = PhoneKnowledgeLoad::Ready;
    state.knowledge.spaces = vec![PhoneKnowledgeSpace {
        id: "s1".to_owned(),
        name: "Handbook".to_owned(),
        nodes: vec![
            node("d1", None, "Onboarding"),
            node("d2", Some("d1"), "First week"),
            node("d3", None, "Expenses"),
        ],
    }];
}

fn hit(document: &str, title: &str) -> PhoneKnowledgeHit {
    PhoneKnowledgeHit {
        document: document.to_owned(),
        title: title.to_owned(),
        snippet: "Claims are paid monthly.".to_owned(),
    }
}

#[test]
fn documents_opens_the_knowledge_base_and_says_it_is_not_offered() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Documents);
    state.documents.phase = ListPhase::Empty;
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "open-knowledge");
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Knowledge);
    assert_eq!(
        rt.state.sent,
        vec![Intent::Knowledge(PhoneKnowledgeIntent::Tree)]
    );
    assert!(has(&rt, "kb-loading"));
    bind::apply(
        &mut rt.state,
        Update::Knowledge(KnowledgeUpdate::Unoffered(PhoneKnowledgeCall::Tree)),
    );
    rt.invalidate();
    settle(&mut rt);
    assert!(has(&rt, "kb-not-offered"));
    assert!(
        !has(&rt, "kb-search"),
        "no search field while the tree's call is not offered"
    );
    assert!(words(&rt).contains("no call for the knowledge base"));
}

#[test]
fn the_tree_drills_down_and_opens_a_document() {
    let (mut state, _) = signed_in(COMPACT);
    with_tree(&mut state);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "kb-space-s1");
    settle(&mut rt);
    assert!(has(&rt, "kb-doc-d1") && has(&rt, "kb-doc-d3"));
    assert!(!has(&rt, "kb-doc-d2"), "a page sits under its parent");
    tap(&mut rt, "kb-doc-d1");
    settle(&mut rt);
    assert!(has(&rt, "kb-doc-d2") && has(&rt, "kb-read-this"));
    tap(&mut rt, "kb-up");
    settle(&mut rt);
    tap(&mut rt, "kb-doc-d3");
    settle(&mut rt);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::KnowledgeDocument("d3".to_owned())
    );
    assert_eq!(
        rt.state.sent,
        vec![Intent::Knowledge(PhoneKnowledgeIntent::Open {
            document: "d3".to_owned(),
            lang: None,
        })]
    );
    assert!(has(&rt, "kb-opening"));
}

#[test]
fn a_search_asks_and_searches_and_the_answer_cites_its_sources() {
    let (mut state, _) = signed_in(COMPACT);
    with_tree(&mut state);
    state.knowledge.query = TextEdit::new("expenses");
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "kb-search");
    rt.key(KeyEvent::from(Key::Enter));
    settle(&mut rt);
    assert_eq!(
        rt.state.sent,
        vec![
            Intent::Knowledge(PhoneKnowledgeIntent::Search("expenses".to_owned())),
            Intent::Knowledge(PhoneKnowledgeIntent::Ask("expenses".to_owned())),
        ]
    );
    rt.state.knowledge_found(&KnowledgeSearchResults {
        hits: Vec::new(),
        mode: KnowledgeSearchMode::TextOnly {
            why: KnowledgeTextOnly::NoEmbedder,
        },
    });
    rt.state.knowledge_refused(PhoneKnowledgeCall::Ask, None);
    rt.invalidate();
    settle(&mut rt);
    let said = words(&rt);
    assert!(said.contains("Nothing matches expenses"), "{said}");
    assert_eq!(rt.state.knowledge.answer, PhoneKnowledgeAnswer::NotOffered);
    rt.state.knowledge.answer = PhoneKnowledgeAnswer::Answered {
        text: "Claims are paid monthly [1].".to_owned(),
        sources: vec![(1, hit("d3", "Expenses"))],
    };
    rt.invalidate();
    settle(&mut rt);
    assert!(has(&rt, "kb-answer-text") && has(&rt, "kb-source-1"));
    tap(&mut rt, "kb-source-1");
    settle(&mut rt);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::KnowledgeDocument("d3".to_owned())
    );
}

#[test]
fn an_answer_with_nothing_found_says_so() {
    let (mut state, _) = signed_in(COMPACT);
    with_tree(&mut state);
    state.knowledge_answered(&KnowledgeAnswer::NotFound {
        searched: Vec::new(),
    });
    let rt = run(state, COMPACT, false);
    assert!(words(&rt).contains("No answer in the documents you can read"));
}

#[test]
fn the_reader_switches_language_and_is_read_only() {
    let (mut state, _) = signed_in(COMPACT);
    with_tree(&mut state);
    state
        .routes
        .push(Screen::KnowledgeDocument("d3".to_owned()));
    let page = &mut state.knowledge.page;
    page.id = Some("d3".to_owned());
    page.title = "Expenses".to_owned();
    page.lang = "en".to_owned();
    page.langs = vec!["en".to_owned(), "nl".to_owned()];
    page.paragraphs = vec!["Claims are paid monthly.".to_owned()];
    page.load = PhoneKnowledgeLoad::Ready;
    let mut rt = run(state, COMPACT, false);
    assert!(has(&rt, "kb-read-only") && has(&rt, "kb-para-0"));
    assert!(words(&rt).contains("Nederlands"));
    let rect = find(&rt, "kb-languages").rect;
    let (x, y) = (
        rect[2].mul_add(0.75, rect[0]),
        rect[3].mul_add(0.5, rect[1]),
    );
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert_eq!(
        rt.state.sent,
        vec![Intent::Knowledge(PhoneKnowledgeIntent::Open {
            document: "d3".to_owned(),
            lang: Some("nl".to_owned()),
        })]
    );
    assert!(has(&rt, "kb-opening"));
}

#[test]
fn every_knowledge_word_is_in_spanish_too() {
    let (mut state, _) = signed_in(COMPACT);
    state.locale = systemprompt_ui_phone::components::locale::Locale::Es;
    with_tree(&mut state);
    state.knowledge.load = PhoneKnowledgeLoad::NotOffered;
    let rt = run(state, COMPACT, false);
    assert!(words(&rt).contains("Aún no disponible en este teléfono"));
}
