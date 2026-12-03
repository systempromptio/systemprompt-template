// The knowledge base on the phone, drawn from its section: the way in from
// Documents, the tree as a drill-down list, the search with its answer, the
// page as rendered Markdown with its languages, a new page, an edit and the
// bin for an account that may write, and each failure said in its place;
// and the section's requests carried out against the knowledge client.

use systemprompt_knowledge_wire::NewKnowledgeSpace;
use systemprompt_knowledge_wire::client::KnowledgeApi;
use systemprompt_knowledge_wire::client::fake::FakeKnowledge;
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::live::{carry_knowledge, knowledge_slug};
use systemprompt_ui_phone::{Intent, Screen};
use systemprompt_ui_sections::knowledge::{
    KnowledgeAnswer, KnowledgeIntent, KnowledgeLoad, KnowledgeOver, KnowledgeRequest, Wrote, answer,
};

use crate::scenes::knowledge::{
    at, knowledge, knowledge_failed, knowledge_page, knowledge_page_read_only, knowledge_search,
    knowledge_space, knowledge_withheld, page,
};
use crate::support::{
    COMPACT, assert_labelled, assert_touch, has, run, settle, signed_in, tap, words,
};

fn sent(
    rt: &mut systemprompt_ui_phone::components::theme::rune::Runtime<
        systemprompt_ui_phone::PhoneState,
    >,
) -> Vec<Intent> {
    std::mem::take(&mut rt.state.sent)
}

#[test]
fn documents_opens_the_knowledge_base_which_reads_its_tree() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Documents);
    let mut rt = run(state, COMPACT, false);
    sent(&mut rt);
    tap(&mut rt, "open-knowledge");
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Knowledge);
    assert_eq!(
        sent(&mut rt),
        vec![Intent::Knowledge(KnowledgeRequest::Tree)]
    );
    assert!(has(&rt, "kb-loading"));
    assert!(!has(&rt, "kb-search"), "no search before the tree answers");
}

#[test]
fn a_failed_tree_offers_a_retry_and_a_withheld_one_states_its_reason() {
    let mut rt = run(knowledge_failed(), COMPACT, false);
    sent(&mut rt);
    assert!(has(&rt, "kb-failed"));
    assert_touch(&rt);
    rt.update(|s, _| s.knowledge_intent(KnowledgeIntent::Refresh));
    settle(&mut rt);
    assert_eq!(
        sent(&mut rt),
        vec![Intent::Knowledge(KnowledgeRequest::Tree)]
    );
    let rt = run(knowledge_withheld(), COMPACT, true);
    assert!(has(&rt, "kb-withheld") && !has(&rt, "kb-failed"));
    assert!(words(&rt).contains("does not offer"), "{}", words(&rt));
}

#[test]
fn the_tree_drills_down_and_opens_a_page_as_rendered_markdown() {
    for dark in [false, true] {
        let mut rt = run(knowledge(), COMPACT, dark);
        sent(&mut rt);
        assert_touch(&rt);
        assert_labelled(&rt);
        tap(&mut rt, "kb-space-s1");
        settle(&mut rt);
        assert!(has(&rt, "kb-doc-d1") && has(&rt, "kb-doc-d3"));
        assert!(!has(&rt, "kb-doc-d2"), "a page sits under its parent");
        tap(&mut rt, "kb-doc-d1");
        settle(&mut rt);
        assert!(has(&rt, "kb-doc-d2") && has(&rt, "kb-read-this"));
        assert_touch(&rt);
        tap(&mut rt, "kb-up");
        settle(&mut rt);
        tap(&mut rt, "kb-doc-d3");
        settle(&mut rt);
        assert_eq!(
            rt.state.routes.top(),
            &Screen::KnowledgeDocument("d3".to_owned())
        );
        assert_eq!(
            sent(&mut rt),
            vec![Intent::Knowledge(KnowledgeRequest::Read {
                document: at("d3"),
                lang: None,
            })]
        );
        assert!(has(&rt, "kb-opening"));
        rt.update(|s, _| answer(s, KnowledgeAnswer::Read(Box::new(page(true)))));
        settle(&mut rt);
        assert!(has(&rt, "kb-markdown") && has(&rt, "kb-languages"));
        let said = words(&rt);
        assert!(
            said.contains("paid monthly") && !said.contains("**"),
            "the Markdown is rendered, not shown raw: {said}"
        );
    }
}

#[test]
fn back_from_a_page_closes_it_and_returns_to_the_list() {
    let mut rt = run(knowledge_page(), COMPACT, false);
    sent(&mut rt);
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Knowledge);
    assert!(rt.state.knowledge.opened.is_none());
    assert_eq!(
        sent(&mut rt),
        vec![Intent::Knowledge(KnowledgeRequest::Close)]
    );
    assert!(has(&rt, "kb-doc-d3"), "where the drill-down stood is kept");
}

#[test]
fn a_search_lists_its_hits_with_the_answer_and_its_sources() {
    let mut rt = run(knowledge_search(), COMPACT, false);
    assert_labelled(&rt);
    for key in ["kb-answer", "kb-source-1", "kb-hit-0", "kb-text-only"] {
        assert!(has(&rt, key), "the search draws {key}");
    }
    sent(&mut rt);
    tap(&mut rt, "kb-hit-0");
    settle(&mut rt);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::KnowledgeDocument("d3".to_owned())
    );
}

#[test]
fn a_page_read_only_offers_no_change_and_one_that_may_be_written_does() {
    let rt = run(knowledge_page_read_only(), COMPACT, false);
    assert!(!has(&rt, "kb-edit") && !has(&rt, "kb-bin"));
    let mut rt = run(knowledge_page(), COMPACT, false);
    sent(&mut rt);
    assert!(has(&rt, "kb-edit") && has(&rt, "kb-bin"));
    tap(&mut rt, "kb-edit");
    settle(&mut rt);
    assert_eq!(rt.state.knowledge.over, Some(KnowledgeOver::Edit));
    assert!(has(&rt, "kb-title") && has(&rt, "kb-body-edit"));
    rt.update(|s, _| s.knowledge.body = TextEdit::new("Paid weekly."));
    tap(&mut rt, "kb-save");
    settle(&mut rt);
    assert_eq!(
        sent(&mut rt),
        vec![Intent::Knowledge(KnowledgeRequest::Save {
            document: at("d3"),
            lang: "en".to_owned(),
            revision: 4,
            title: "Expenses".to_owned(),
            body: "Paid weekly.".to_owned(),
        })]
    );
}

#[test]
fn the_bin_is_asked_once_and_takes_the_page_with_it() {
    let mut rt = run(knowledge_page(), COMPACT, false);
    sent(&mut rt);
    tap(&mut rt, "kb-bin");
    settle(&mut rt);
    assert!(has(&rt, "kb-bin-ask-confirm"), "a centred question");
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    assert_eq!(rt.state.knowledge.over, None, "back puts the question away");
    assert!(sent(&mut rt).is_empty());
    tap(&mut rt, "kb-bin");
    settle(&mut rt);
    tap(&mut rt, "kb-bin-ask-confirm");
    settle(&mut rt);
    assert_eq!(
        sent(&mut rt),
        vec![Intent::Knowledge(KnowledgeRequest::Bin(at("d3")))]
    );
    rt.update(|s, _| answer(s, KnowledgeAnswer::Wrote(Wrote::Binned(at("d3")))));
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Knowledge, "its page leaves");
    assert!(!has(&rt, "kb-doc-d3") && has(&rt, "kb-notice"));
}

#[test]
fn a_new_page_is_titled_on_a_sheet_and_opens_once_the_instance_holds_it() {
    let mut rt = run(knowledge_space(), COMPACT, false);
    sent(&mut rt);
    tap(&mut rt, "kb-new");
    settle(&mut rt);
    assert_eq!(rt.state.knowledge.over, Some(KnowledgeOver::New));
    tap(&mut rt, "kb-create");
    settle(&mut rt);
    assert!(sent(&mut rt).is_empty() && rt.state.knowledge.needs_title);
    rt.update(|s, _| s.knowledge.title = TextEdit::new("Travel"));
    tap(&mut rt, "kb-create");
    settle(&mut rt);
    assert_eq!(
        sent(&mut rt),
        vec![Intent::Knowledge(KnowledgeRequest::Create {
            space: at("s1"),
            parent: None,
            title: "Travel".to_owned(),
        })]
    );
    let mut made = page(true);
    made.id = at("d9");
    made.title = "Travel".to_owned();
    rt.update(|s, _| answer(s, KnowledgeAnswer::Wrote(Wrote::Created(Box::new(made)))));
    settle(&mut rt);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::KnowledgeDocument("d9".to_owned())
    );
}

#[test]
fn a_slug_is_the_title_in_lower_case_with_single_dashes() {
    assert_eq!(
        knowledge_slug("  First week: what to do! "),
        "first-week-what-to-do"
    );
}

#[tokio::test]
async fn the_requests_are_carried_out_against_the_knowledge_client() {
    let api = FakeKnowledge::default();
    let space = api
        .create_space(&NewKnowledgeSpace {
            slug: "handbook".to_owned(),
            name: "Handbook".to_owned(),
            default_lang: "en".to_owned(),
            langs: vec!["en".to_owned()],
            properties: Default::default(),
        })
        .await
        .expect("a space");
    let space = at(space.id.as_str());
    let made = carry_knowledge(
        &api,
        KnowledgeRequest::Create {
            space: space.clone(),
            parent: None,
            title: "Expenses".to_owned(),
        },
    )
    .await
    .expect("the page is created");
    let Some(KnowledgeAnswer::Wrote(Wrote::Created(made))) = made else {
        panic!("a created page, not {made:?}");
    };
    assert!(made.may_write && made.lang == "en" && made.title == "Expenses");
    let saved = carry_knowledge(
        &api,
        KnowledgeRequest::Save {
            document: made.id.clone(),
            lang: made.lang.clone(),
            revision: made.revision,
            title: "Expenses".to_owned(),
            body: "Paid monthly.".to_owned(),
        },
    )
    .await
    .expect("the page is saved");
    let Some(KnowledgeAnswer::Wrote(Wrote::Saved(saved))) = saved else {
        panic!("a saved page, not {saved:?}");
    };
    assert!(saved.body == "Paid monthly." && saved.revision > made.revision);
    let stale = KnowledgeRequest::Save {
        document: made.id.clone(),
        lang: made.lang.clone(),
        revision: made.revision,
        title: "Expenses".to_owned(),
        body: "Paid weekly.".to_owned(),
    };
    let refused = carry_knowledge(&api, stale)
        .await
        .expect_err("an older revision");
    assert_eq!(
        systemprompt_ui_phone::bind::knowledge::problem(&refused),
        systemprompt_ui_sections::knowledge::KnowledgeProblem::Conflict
    );
    let tree = carry_knowledge(&api, KnowledgeRequest::Tree)
        .await
        .expect("the tree");
    let Some(KnowledgeAnswer::Tree(spaces)) = tree else {
        panic!("a tree, not {tree:?}");
    };
    assert!(spaces[0].may_write && spaces[0].nodes[0].id == made.id);
    let found = carry_knowledge(&api, KnowledgeRequest::Search("monthly".to_owned())).await;
    assert!(
        matches!(found, Ok(Some(KnowledgeAnswer::Found { .. }))),
        "{found:?}"
    );
    let binned = carry_knowledge(&api, KnowledgeRequest::Bin(made.id.clone())).await;
    assert!(matches!(
        binned,
        Ok(Some(KnowledgeAnswer::Wrote(Wrote::Binned(_))))
    ));
    let closed = carry_knowledge(&api, KnowledgeRequest::Close)
        .await
        .expect("no call");
    assert!(closed.is_none());
    let mut state = knowledge();
    assert_eq!(state.knowledge.load, KnowledgeLoad::Ready);
    state.knowledge_intent(KnowledgeIntent::Drill(at("s1")));
}
