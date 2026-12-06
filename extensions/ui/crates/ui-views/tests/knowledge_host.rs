// Knowledge reached from the Brain: the Brain page draws the entry, a press
// on it sends the host OpenKnowledge and the host draws the knowledge page
// in the Brain's place; a node pressed opens its document; the page's states
// (loading, refused, failed, no folders, an empty folder, a language missing)
// draw in every language, and access is read-only below the share level.

use systemprompt_screens::brain::Load;
use systemprompt_ui_views::brain::{BrainHost, BrainIntent, BrainPage, brain_page};
use systemprompt_ui_views::components::graph::GraphState;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::drive::knowledge::{
    ENTRY_KEY, KNOWLEDGE_KEY, KnowledgeHost, KnowledgeIntent, KnowledgeListing, KnowledgeRead,
    KnowledgeStore, knowledge_page, node_key,
};
use systemprompt_ui_views::frame::SizeClass;

use crate::knowledge_model::listing;
use crate::views_support::{BRAND, COMPACT, REGULAR, assert_state, fixture, has, run, tokens};

struct App {
    size: SizeClass,
    locale: Locale,
    brain: BrainPage,
    search: TextEdit,
    graph: GraphState,
    store: Option<KnowledgeStore>,
    read: KnowledgeRead,
    brain_sent: Vec<BrainIntent>,
    sent: Vec<KnowledgeIntent>,
}

impl App {
    fn new(size: SizeClass) -> Self {
        Self {
            size,
            locale: Locale::En,
            brain: fixture::brain(Load::Ready(fixture::facts())),
            search: TextEdit::default(),
            graph: GraphState::default(),
            store: None,
            read: KnowledgeRead::Ready,
            brain_sent: Vec::new(),
            sent: Vec::new(),
        }
    }
}

fn brain(app: &mut App, intent: BrainIntent) {
    if intent == BrainIntent::OpenKnowledge {
        let mut store = KnowledgeStore::default();
        store.refresh(listing());
        app.store = Some(store);
    }
    app.brain_sent.push(intent);
}

fn knowledge(app: &mut App, intent: KnowledgeIntent) {
    app.sent.push(intent.clone());
    let Some(store) = app.store.as_mut() else {
        return;
    };
    match intent {
        KnowledgeIntent::Back => app.store = None,
        KnowledgeIntent::OpenNode(id) => {
            store.select(&id);
        },
        KnowledgeIntent::CloseNode => store.close(),
        KnowledgeIntent::Retry | KnowledgeIntent::ManageAccess(_) => {},
    }
}

const BRAIN: BrainHost<App> = BrainHost {
    search: |a| &mut a.search,
    graph: |a| &mut a.graph,
    send: brain,
    subject: |a| &mut a.search,
    field: |a, _| &mut a.search,
    edit_field: |a, _| &mut a.search,
    note: |a| &mut a.search,
    find: |a| &mut a.search,
};

const KNOWLEDGE: KnowledgeHost<App> = KnowledgeHost { send: knowledge };

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(BRAND, false);
    if let Some(store) = &app.store {
        let page = store.page(app.read.clone(), app.locale, None);
        return knowledge_page(t, &page, KNOWLEDGE, app.size);
    }
    let mut page = app.brain.clone();
    page.locale = app.locale;
    brain_page(t, &page, &app.search, BRAIN, app.size)
}

fn tap(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} is laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

fn opened(size: SizeClass, at: (f32, f32)) -> Runtime<App> {
    let mut rt = run(App::new(size), view, at, false);
    assert!(
        has(&rt, ENTRY_KEY),
        "the Brain page draws the Knowledge entry"
    );
    tap(&mut rt, ENTRY_KEY);
    rt
}

#[test]
fn the_brain_entry_opens_knowledge_in_the_host() {
    let mut rt = opened(SizeClass::Regular, REGULAR);
    rt.update(|a, _| assert_eq!(a.brain_sent, vec![BrainIntent::OpenKnowledge]));
    assert!(has(&rt, KNOWLEDGE_KEY), "the host draws the knowledge page");
    assert!(has(&rt, &node_key("onboarding")));
    assert!(has(&rt, "knowledge-none"), "no node chosen yet");
    assert_state(&rt, SizeClass::Regular);
    tap(&mut rt, "knowledge-to-brain");
    assert!(!has(&rt, KNOWLEDGE_KEY));
}

#[test]
fn a_node_pressed_opens_its_document_and_its_access_reads_only() {
    let mut rt = opened(SizeClass::Regular, REGULAR);
    rt.update(|a, _| a.locale = Locale::Nl);
    rt.frame(0.0);
    tap(&mut rt, &node_key("onboarding"));
    rt.update(|a, _| {
        assert!(
            a.sent
                .iter()
                .any(|i| matches!(i, KnowledgeIntent::OpenNode(id) if id.0 == "onboarding"))
        );
    });
    assert!(has(&rt, "knowledge-document"));
    assert!(
        has(&rt, "knowledge-not-translated"),
        "nl falls back to English"
    );
    assert!(has(&rt, "knowledge-access-read-only"));
    assert!(!has(&rt, "knowledge-manage-access"));
    tap(&mut rt, &node_key("pricing"));
    assert!(
        has(&rt, "knowledge-manage-access"),
        "an owner may change access"
    );
    tap(&mut rt, &node_key("draft"));
    assert!(has(&rt, "knowledge-folder-empty"));
}

#[test]
fn at_compact_the_document_replaces_the_tree_and_comes_back() {
    let mut rt = opened(SizeClass::Compact, COMPACT);
    tap(&mut rt, &node_key("onboarding"));
    assert!(!has(&rt, "knowledge-tree"));
    tap(&mut rt, "knowledge-all");
    assert!(has(&rt, "knowledge-tree"));
    assert_state(&rt, SizeClass::Compact);
}

#[test]
fn every_state_draws_in_every_language() {
    for locale in Locale::ALL {
        for (read, key) in [
            (KnowledgeRead::Loading, "knowledge-loading"),
            (KnowledgeRead::Denied, "knowledge-denied"),
            (
                KnowledgeRead::Failed {
                    cause: "down".to_owned(),
                },
                "knowledge-failed",
            ),
        ] {
            let mut rt = opened(SizeClass::Regular, REGULAR);
            rt.update(|a, _| {
                a.locale = locale;
                a.read = read.clone();
            });
            rt.frame(0.0);
            assert!(has(&rt, key), "{key} in {locale:?}");
        }
        let mut rt = opened(SizeClass::Regular, REGULAR);
        rt.update(|a, _| {
            a.locale = locale;
            if let Some(store) = a.store.as_mut() {
                store.refresh(KnowledgeListing::default());
            }
        });
        rt.frame(0.0);
        assert!(has(&rt, "knowledge-empty"), "no folders in {locale:?}");
    }
}
