// What the Brain does with what its host heard back.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::brain::{
    BrainAnswer as A, BrainAsked, BrainCapability, BrainIntent as I, BrainLoad, BrainNotice,
    BrainProblem, BrainRequest as R, Done, FactAct, FactRead, FactStatus, Over, ProposalState,
    Ruling,
};

use super::{Fake, at, fact, facts, noon, proposal, three};

fn refused(asked: BrainAsked, problem: BrainProblem) -> A {
    A::Refused { asked, problem }
}

#[test]
fn the_load_follows_the_read() {
    let mut fake = Fake::default();
    assert_eq!(fake.state.load(), BrainLoad::Loading);
    fake.hear(A::Facts(Box::new(facts(Vec::new(), false))));
    assert_eq!(fake.state.load(), BrainLoad::Empty);
    fake.hear(A::Facts(Box::new(facts(three(), false))));
    assert_eq!(fake.state.load(), BrainLoad::Ready);
}

#[test]
fn a_failed_first_read_is_a_failure_and_a_later_one_leaves_the_rows_stale() {
    let mut fake = Fake::default();
    fake.hear(refused(BrainAsked::Read, BrainProblem::Unreachable));
    assert_eq!(
        fake.state.load(),
        BrainLoad::Failed {
            cause: "The instance cannot be reached.".to_owned()
        }
    );
    fake.hear(A::Facts(Box::new(facts(three(), false))));
    fake.hear(refused(BrainAsked::Read, BrainProblem::Limit));
    assert_eq!(
        fake.state.load(),
        BrainLoad::Stale {
            since: noon(),
            cause: "The instance asked this device to wait before trying again.".to_owned()
        }
    );
    assert_eq!(fake.state.rows().len(), 3);
}

#[test]
fn a_brain_not_enabled_and_a_host_that_withholds_it_are_reasons_not_failures() {
    let mut fake = Fake::default();
    fake.hear(refused(BrainAsked::Read, BrainProblem::Disabled));
    assert_eq!(
        fake.state.load(),
        BrainLoad::Refused {
            reason: "The brain is not enabled on this instance.".to_owned()
        }
    );
    let mut fake = Fake::read(three(), false);
    let capability = BrainCapability::Facts;
    fake.hear(refused(
        BrainAsked::Read,
        BrainProblem::Withheld { capability },
    ));
    assert_eq!(
        fake.state.load(),
        BrainLoad::Refused {
            reason: "Reading facts is not available on this device yet.".to_owned()
        },
        "a standing reason is said over rows read before it"
    );
}

#[test]
fn the_open_fact_takes_its_read_and_another_facts_read_is_dropped() {
    let mut fake = Fake::read(three(), false);
    fake.press(I::Open(at("a")));
    let mut read = fact("b", FactStatus::Confirmed);
    fake.hear(A::Fact(Box::new(FactRead {
        row: read.clone(),
        timeline: Vec::new(),
    })));
    assert!(fake.state.opened.as_ref().is_some_and(|o| o.row.is_none()));
    read.id = at("a");
    read.pinned = true;
    fake.hear(A::Fact(Box::new(FactRead {
        row: read,
        timeline: Vec::new(),
    })));
    assert!(fake.state.open_row().is_some_and(|row| row.pinned));
    fake.hear(refused(BrainAsked::Fact, BrainProblem::NotFound));
    let failed = fake.state.opened.as_ref().and_then(|open| open.failed);
    assert_eq!(failed, Some(BrainProblem::NotFound));
}

#[test]
fn an_act_carried_out_or_refused_frees_the_fact_and_is_said() {
    let mut fake = Fake::opened();
    fake.press(I::Act(FactAct::Pin));
    fake.hear(A::Done(Done::Acted(FactAct::Pin)));
    assert_eq!(fake.state.acting, None);
    let said = fake.state.notice.clone().map(|n| n.text(Locale::En));
    assert_eq!(said.as_deref(), Some("Fact pinned."));
    fake.press(I::Act(FactAct::Confirm));
    assert_eq!(fake.state.notice, None, "the next press clears it");
    fake.hear(refused(
        BrainAsked::Act(FactAct::Confirm),
        BrainProblem::Conflict,
    ));
    assert_eq!(fake.state.acting, None);
    assert_eq!(
        fake.state.notice,
        Some(BrainNotice::Refused(BrainProblem::Conflict))
    );
}

#[test]
fn a_refused_entry_keeps_its_form_and_an_accepted_one_puts_it_away() {
    let mut fake = Fake::read(three(), false);
    fake.press(I::AddFact);
    fake.state.kind.text = "decision".to_owned();
    fake.state.subject.text = "client:acme".to_owned();
    fake.state.fields.text = "statement: Acme pays late".to_owned();
    fake.press(I::SubmitFact);
    fake.hear(refused(BrainAsked::Enter, BrainProblem::Invalid));
    assert_eq!(fake.state.saving, None);
    assert_eq!(fake.state.over, Some(Over::Enter), "to be sent again");
    assert_eq!(fake.state.kind.text, "decision");
    assert_eq!(fake.press(I::SubmitFact).len(), 1);
    fake.hear(A::Done(Done::Entered));
    assert_eq!(fake.state.over, None);
    assert_eq!(fake.state.saving, None);
    assert_eq!(fake.state.notice, Some(BrainNotice::Done(Done::Entered)));
}

#[test]
fn an_erased_fact_closes_its_page() {
    let mut fake = Fake::opened();
    fake.press(I::AskErase);
    fake.press(I::Erase);
    assert_eq!(fake.hear(A::Done(Done::Erased(at("a")))), [R::Close]);
    assert_eq!(fake.state.opened, None);
    assert_eq!(fake.state.saving, None);
    let said = fake.state.notice.clone().map(|n| n.text(Locale::Nl));
    assert_eq!(said.as_deref(), Some("Feit gewist."));
}

#[test]
fn a_refused_erasure_keeps_the_fact_open_and_says_why() {
    let mut fake = Fake::opened();
    fake.press(I::AskErase);
    fake.press(I::Erase);
    assert_eq!(
        fake.hear(refused(BrainAsked::Erase, BrainProblem::Forbidden)),
        []
    );
    assert!(fake.state.opened.is_some());
    assert_eq!(fake.state.saving, None);
    assert_eq!(
        fake.state.notice,
        Some(BrainNotice::Refused(BrainProblem::Forbidden))
    );
}

#[test]
fn a_decision_answered_frees_the_queue_and_the_proposals_are_replaced() {
    let mut fake = Fake::default();
    fake.hear(A::Proposals(vec![proposal("p1", ProposalState::Open)]));
    fake.press(I::Approve(at("p1")));
    fake.hear(A::Done(Done::Decided(Ruling::Approve)));
    assert_eq!(fake.state.deciding, None);
    fake.hear(A::Proposals(vec![proposal("p1", ProposalState::Approved)]));
    assert_eq!(fake.state.open_proposals(), 0);
    fake.hear(refused(BrainAsked::Proposals, BrainProblem::Forbidden));
    assert_eq!(fake.state.proposals_failed, Some(BrainProblem::Forbidden));
    assert_eq!(fake.state.proposals.as_ref().map(Vec::len), Some(1), "kept");
}

#[test]
fn more_facts_refused_frees_the_ask_and_is_said() {
    let mut fake = Fake::read(three(), true);
    fake.press(I::More);
    fake.hear(refused(BrainAsked::More, BrainProblem::Limit));
    assert!(!fake.state.reading_more);
    assert_eq!(
        fake.state.notice,
        Some(BrainNotice::Refused(BrainProblem::Limit))
    );
}

#[test]
fn every_language_answers_every_key_with_the_same_placeholders() {
    systemprompt_ui_components::locale::parity::assert_parity::<
        systemprompt_ui_sections::brain::BrainSay,
    >();
}
