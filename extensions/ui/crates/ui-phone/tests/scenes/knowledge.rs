// The knowledge base's scenes: the phone given what its calls answered,
// then pressed as a person would, so each picture is a state the section
// reaches.

use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::{PhoneState, Screen};
use systemprompt_ui_sections::knowledge::{
    Asked, Capability, KnowledgeAnswer, KnowledgeIntent, KnowledgeProblem, PageNode, PageRead,
    Reply, SearchHit, SpaceRow, answer,
};
use systemprompt_ui_sections::row::RowRef;

use crate::support::{COMPACT, signed_in};

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

fn node(id: &str, parent: Option<&str>, title: &str) -> PageNode {
    PageNode {
        id: at(id),
        parent: parent.map(at),
        title: title.to_owned(),
    }
}

pub(crate) fn tree(may_write: bool) -> Vec<SpaceRow> {
    vec![
        SpaceRow {
            id: at("s1"),
            name: "Handbook".to_owned(),
            may_write,
            nodes: vec![
                node("d1", None, "Onboarding"),
                node("d2", Some("d1"), "First week"),
                node("d3", None, "Expenses"),
            ],
        },
        SpaceRow {
            id: at("s2"),
            name: "Engineering".to_owned(),
            may_write,
            nodes: vec![node("d4", None, "Release checklist")],
        },
    ]
}

pub(crate) fn page(may_write: bool) -> PageRead {
    PageRead {
        id: at("d3"),
        title: "Expenses".to_owned(),
        lang: "en".to_owned(),
        langs: vec!["en".to_owned(), "fr".to_owned()],
        body: "# Claims\n\nClaims are **paid monthly**, with the salary run.\n\n\
               ## What to send\n\n- The receipt\n- The project it belongs to\n\n\
               Ask [finance](https://example.com/finance) about anything over the limit."
            .to_owned(),
        revision: 4,
        may_write,
    }
}

pub(crate) fn hit() -> SearchHit {
    SearchHit {
        document: at("d3"),
        title: "Expenses".to_owned(),
        snippet: "Claims are paid monthly, with the salary run.".to_owned(),
    }
}

pub(crate) fn knowledge_loading() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Documents);
    state.knowledge_enter();
    state
}

pub(crate) fn knowledge_with(may_write: bool) -> PhoneState {
    let mut state = knowledge_loading();
    answer(&mut state, KnowledgeAnswer::Tree(tree(may_write)));
    state
}

pub(crate) fn knowledge() -> PhoneState {
    knowledge_with(true)
}

pub(crate) fn knowledge_space() -> PhoneState {
    let mut state = knowledge();
    state.knowledge_intent(KnowledgeIntent::Drill(at("s1")));
    state
}

pub(crate) fn knowledge_new() -> PhoneState {
    let mut state = knowledge_space();
    state.knowledge_intent(KnowledgeIntent::NewPage);
    state
}

pub(crate) fn knowledge_search() -> PhoneState {
    let mut state = knowledge();
    state.knowledge.query = TextEdit::new("expenses");
    state.knowledge_intent(KnowledgeIntent::Search);
    answer(
        &mut state,
        KnowledgeAnswer::Found {
            hits: vec![hit()],
            text_only: true,
        },
    );
    answer(
        &mut state,
        KnowledgeAnswer::Answered(Reply::Answered {
            text: "Claims are paid monthly [1].".to_owned(),
            sources: vec![(1, hit())],
        }),
    );
    state
}

pub(crate) fn knowledge_failed() -> PhoneState {
    let mut state = knowledge_loading();
    answer(
        &mut state,
        KnowledgeAnswer::Refused {
            asked: Asked::Tree,
            problem: KnowledgeProblem::Unreachable,
        },
    );
    state
}

pub(crate) fn knowledge_withheld() -> PhoneState {
    let mut state = knowledge_loading();
    answer(
        &mut state,
        KnowledgeAnswer::Refused {
            asked: Asked::Tree,
            problem: KnowledgeProblem::Withheld {
                capability: Capability::Reading,
            },
        },
    );
    state
}

pub(crate) fn knowledge_page_with(may_write: bool) -> PhoneState {
    let mut state = knowledge_with(may_write);
    state.knowledge_intent(KnowledgeIntent::Drill(at("s1")));
    state.knowledge_intent(KnowledgeIntent::Open(at("d3")));
    answer(&mut state, KnowledgeAnswer::Read(Box::new(page(may_write))));
    state
}

pub(crate) fn knowledge_page() -> PhoneState {
    knowledge_page_with(true)
}

pub(crate) fn knowledge_page_read_only() -> PhoneState {
    knowledge_page_with(false)
}

pub(crate) fn knowledge_page_edit() -> PhoneState {
    let mut state = knowledge_page();
    state.knowledge_intent(KnowledgeIntent::EditPage);
    state
}

pub(crate) fn knowledge_page_bin() -> PhoneState {
    let mut state = knowledge_page();
    state.knowledge_intent(KnowledgeIntent::AskBin);
    state
}
