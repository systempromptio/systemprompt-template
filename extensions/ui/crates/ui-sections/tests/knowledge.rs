// The knowledge base's reducer under a recording port: every request the
// section hands its host is kept in order, and nothing is carried out.

use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_sections::knowledge::{
    Answering, Asked, Capability, KnowledgeAnswer as A, KnowledgeIntent as I, KnowledgeLoad,
    KnowledgeNotice, KnowledgeOver, KnowledgePort, KnowledgeProblem, KnowledgeRequest as R,
    KnowledgeSay, KnowledgeState, PageNode, PageRead, Reply, SearchHit, SpaceRow, Writing, Wrote,
    answer, dispatch, enter,
};
use systemprompt_ui_sections::row::RowRef;

#[derive(Debug, Default)]
struct Fake {
    state: KnowledgeState,
    asked: Vec<R>,
}

impl KnowledgePort for Fake {
    fn knowledge(&mut self) -> &mut KnowledgeState {
        &mut self.state
    }

    fn request(&mut self, request: R) {
        self.asked.push(request);
    }
}

impl Fake {
    fn press(&mut self, intent: I) -> Vec<R> {
        dispatch(self, intent);
        std::mem::take(&mut self.asked)
    }

    fn hear(&mut self, heard: A) -> Vec<R> {
        answer(self, heard);
        std::mem::take(&mut self.asked)
    }

    // The handbook read, with one page holding another.
    fn read() -> Self {
        let mut fake = Self::default();
        fake.hear(A::Tree(vec![handbook(true)]));
        fake
    }

    // The handbook read, drilled into, and Expenses open and read.
    fn opened(may_write: bool) -> Self {
        let mut fake = Self::read();
        fake.press(I::Drill(at("s1")));
        fake.press(I::Open(at("d3")));
        fake.hear(A::Read(Box::new(page("d3", "Expenses", may_write))));
        fake
    }
}

fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

fn node(id: &str, parent: Option<&str>, title: &str) -> PageNode {
    PageNode {
        id: at(id),
        parent: parent.map(at),
        title: title.to_owned(),
    }
}

fn handbook(may_write: bool) -> SpaceRow {
    SpaceRow {
        id: at("s1"),
        name: "Handbook".to_owned(),
        may_write,
        nodes: vec![
            node("d1", None, "Onboarding"),
            node("d2", Some("d1"), "First week"),
            node("d3", None, "Expenses"),
        ],
    }
}

fn page(id: &str, title: &str, may_write: bool) -> PageRead {
    PageRead {
        id: at(id),
        title: title.to_owned(),
        lang: "en".to_owned(),
        langs: vec!["en".to_owned(), "fr".to_owned()],
        body: "# Claims\n\nPaid monthly.".to_owned(),
        revision: 4,
        may_write,
    }
}

fn hit() -> SearchHit {
    SearchHit {
        document: at("d3"),
        title: "Expenses".to_owned(),
        snippet: "Claims are paid monthly.".to_owned(),
    }
}

#[test]
fn entering_reads_the_tree_and_keeps_where_the_drill_down_stood() {
    let mut fake = Fake::read();
    fake.press(I::Drill(at("s1")));
    enter(&mut fake, systemprompt_ui_components::locale::Locale::Fr);
    assert_eq!(std::mem::take(&mut fake.asked), vec![R::Tree]);
    assert_eq!(fake.state.trail, vec![at("s1")]);
    assert_eq!(fake.state.load, KnowledgeLoad::Ready, "what was read stays");
    let mut fresh = Fake::default();
    enter(&mut fresh, systemprompt_ui_components::locale::Locale::En);
    assert_eq!(fresh.state.load, KnowledgeLoad::Loading);
}

#[test]
fn the_drill_down_goes_into_a_space_then_a_page_that_has_pages_and_back() {
    let mut fake = Fake::read();
    assert!(fake.state.place().is_none(), "the spaces are the top");
    fake.press(I::Drill(at("nowhere")));
    assert!(
        fake.state.trail.is_empty(),
        "an unknown space is not entered"
    );
    fake.press(I::Drill(at("s1")));
    let place = fake.state.place().expect("the space");
    assert_eq!(place.name(), "Handbook");
    assert_eq!(place.nodes.len(), 2, "its top pages only");
    fake.press(I::Drill(at("d3")));
    assert_eq!(fake.state.trail.len(), 1, "a page with none under it opens");
    fake.press(I::Drill(at("d1")));
    let place = fake.state.place().expect("the page");
    assert_eq!(place.name(), "Onboarding");
    assert_eq!(place.nodes[0].title, "First week");
    assert_eq!(
        fake.state.above().map(|p| p.name().to_owned()).as_deref(),
        Some("Handbook")
    );
    fake.press(I::Up);
    fake.press(I::Up);
    assert!(fake.state.trail.is_empty());
}

#[test]
fn a_tree_read_again_drops_the_part_of_the_trail_it_does_not_hold() {
    let mut fake = Fake::read();
    fake.press(I::Drill(at("s1")));
    fake.press(I::Drill(at("d1")));
    let mut smaller = handbook(true);
    smaller.nodes.retain(|n| n.id == at("d3"));
    fake.hear(A::Tree(vec![smaller]));
    assert_eq!(fake.state.trail, vec![at("s1")]);
}

#[test]
fn a_page_opens_loading_is_read_and_changes_language() {
    let mut fake = Fake::read();
    let asked = fake.press(I::Open(at("d3")));
    assert_eq!(
        asked,
        vec![R::Read {
            document: at("d3"),
            lang: None
        }]
    );
    assert_eq!(
        fake.state.opened.as_ref().map(|o| o.load),
        Some(KnowledgeLoad::Loading)
    );
    fake.hear(A::Read(Box::new(page("other", "Other", false))));
    assert!(
        fake.state.page().is_none(),
        "another page's read is dropped"
    );
    fake.hear(A::Read(Box::new(page("d3", "Expenses", false))));
    assert_eq!(fake.state.page().map(|p| p.revision), Some(4));
    assert!(fake.press(I::Language(0)).is_empty(), "already in English");
    assert_eq!(
        fake.press(I::Language(1)),
        vec![R::Read {
            document: at("d3"),
            lang: Some("fr".to_owned())
        }]
    );
    assert_eq!(fake.press(I::Close), vec![R::Close]);
    assert!(fake.press(I::Close).is_empty(), "nothing open to close");
}

#[test]
fn a_search_asks_for_hits_and_an_answer_and_an_empty_one_clears_both() {
    let mut fake = Fake::read();
    assert!(fake.press(I::Search).is_empty(), "nothing typed");
    fake.state.query = TextEdit::new("  expenses ");
    let asked = fake.press(I::Search);
    assert_eq!(
        asked,
        vec![
            R::Search("expenses".to_owned()),
            R::Ask("expenses".to_owned())
        ]
    );
    assert_eq!(fake.state.answer, Answering::Asking);
    fake.hear(A::Found {
        hits: vec![hit()],
        text_only: true,
    });
    fake.hear(A::Answered(Reply::Answered {
        text: "Monthly [1].".to_owned(),
        sources: vec![(1, hit())],
    }));
    assert_eq!(fake.state.searched, KnowledgeLoad::Ready);
    assert!(fake.state.text_only && fake.state.hits.len() == 1);
    assert!(matches!(fake.state.answer, Answering::Answered { .. }));
    fake.state.query = TextEdit::new("");
    fake.press(I::Search);
    assert_eq!(fake.state.searched, KnowledgeLoad::Idle);
    assert!(fake.state.hits.is_empty() && fake.state.answer == Answering::None);
}

#[test]
fn each_refused_reading_fails_in_its_own_place() {
    let mut fake = Fake::opened(false);
    let off = KnowledgeProblem::SearchOff;
    for asked in [Asked::Tree, Asked::Read, Asked::Search, Asked::Ask] {
        fake.hear(A::Refused {
            asked,
            problem: off,
        });
    }
    let failed = KnowledgeLoad::Failed(off);
    assert_eq!(fake.state.load, failed);
    assert_eq!(fake.state.opened.as_ref().map(|o| o.load), Some(failed));
    assert_eq!(fake.state.searched, failed);
    assert_eq!(fake.state.answer, Answering::Failed(off));
    assert!(fake.state.notice.is_none(), "a reading is not a notice");
    let withheld = KnowledgeProblem::Withheld {
        capability: Capability::Reading,
    };
    assert!(withheld.is_standing() && !off.is_standing());
}

#[test]
fn a_new_page_needs_a_title_and_goes_where_the_drill_down_stands() {
    let mut fake = Fake::read();
    fake.press(I::NewPage);
    assert_eq!(fake.state.over, None, "not at the top, where no space is");
    fake.press(I::Drill(at("s1")));
    fake.press(I::Drill(at("d1")));
    fake.press(I::NewPage);
    assert_eq!(fake.state.over, Some(KnowledgeOver::New));
    assert!(fake.press(I::SubmitNew).is_empty() && fake.state.needs_title);
    fake.state.title = TextEdit::new(" Second week ");
    assert_eq!(
        fake.press(I::SubmitNew),
        vec![R::Create {
            space: at("s1"),
            parent: Some(at("d1")),
            title: "Second week".to_owned(),
        }]
    );
    assert_eq!(fake.state.writing, Some(Writing::Create));
    assert!(fake.press(I::SubmitNew).is_empty(), "not sent twice");
    let asked = fake.hear(A::Wrote(Wrote::Created(Box::new(page(
        "d9",
        "Second week",
        true,
    )))));
    assert_eq!(
        asked,
        vec![R::Tree],
        "the page is held already; the tree is read"
    );
    assert_eq!(fake.state.page().map(|p| p.id.clone()), Some(at("d9")));
    assert_eq!(fake.state.notice, Some(KnowledgeNotice::Created));
    assert!(fake.state.over.is_none() && fake.state.writing.is_none());
}

#[test]
fn a_space_this_account_may_not_write_to_takes_no_new_page() {
    let mut fake = Fake::default();
    fake.hear(A::Tree(vec![handbook(false)]));
    fake.press(I::Drill(at("s1")));
    fake.press(I::NewPage);
    assert_eq!(fake.state.over, None);
    let mut reader = Fake::opened(false);
    reader.press(I::EditPage);
    reader.press(I::AskBin);
    assert_eq!(reader.state.over, None, "a page read only is not changed");
}

#[test]
fn an_edit_is_saved_against_the_revision_read_and_a_conflict_keeps_the_form() {
    let mut fake = Fake::opened(true);
    fake.press(I::EditPage);
    assert_eq!(fake.state.over, Some(KnowledgeOver::Edit));
    assert_eq!(fake.state.title.text, "Expenses");
    fake.state.body = TextEdit::new("Paid weekly.");
    let asked = fake.press(I::SavePage);
    assert_eq!(
        asked,
        vec![R::Save {
            document: at("d3"),
            lang: "en".to_owned(),
            revision: 4,
            title: "Expenses".to_owned(),
            body: "Paid weekly.".to_owned(),
        }]
    );
    fake.hear(A::Refused {
        asked: Asked::Save,
        problem: KnowledgeProblem::Conflict,
    });
    assert_eq!(fake.state.over, Some(KnowledgeOver::Edit), "the form stays");
    assert_eq!(fake.state.body.text, "Paid weekly.");
    assert_eq!(
        fake.state.notice,
        Some(KnowledgeNotice::Refused(KnowledgeProblem::Conflict))
    );
    fake.press(I::SavePage);
    let mut saved = page("d3", "Claims", true);
    saved.revision = 5;
    fake.hear(A::Wrote(Wrote::Saved(Box::new(saved))));
    assert_eq!(fake.state.page().map(|p| p.revision), Some(5));
    assert_eq!(
        fake.state.spaces[0].nodes[2].title, "Claims",
        "the tree too"
    );
    assert_eq!(fake.state.over, None);
}

#[test]
fn the_bin_is_sent_only_from_its_question_and_takes_the_page_with_it() {
    let mut fake = Fake::opened(true);
    assert!(fake.press(I::Bin).is_empty(), "not without the question");
    fake.press(I::AskBin);
    fake.press(I::Dismiss);
    assert!(fake.press(I::Bin).is_empty(), "the question was put away");
    fake.press(I::AskBin);
    assert_eq!(fake.press(I::Bin), vec![R::Bin(at("d3"))]);
    let asked = fake.hear(A::Wrote(Wrote::Binned(at("d3"))));
    assert_eq!(asked, vec![R::Close], "its page leaves");
    assert!(fake.state.opened.is_none());
    assert!(fake.state.spaces[0].nodes.iter().all(|n| n.id != at("d3")));
    assert_eq!(fake.state.notice, Some(KnowledgeNotice::Binned));
}

#[test]
fn a_request_names_what_its_refusal_answers() {
    assert_eq!(R::Tree.asked(), Some(Asked::Tree));
    assert_eq!(R::Bin(at("d3")).asked(), Some(Asked::Bin));
    assert_eq!(R::Close.asked(), None);
}

#[test]
fn every_language_answers_every_knowledge_key_with_the_same_placeholders() {
    systemprompt_ui_components::locale::parity::assert_parity::<KnowledgeSay>();
}
