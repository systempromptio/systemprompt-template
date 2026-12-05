// The Brain drawn from its section: the facts as rows with their status,
// one opened on its own page, the filter, a reason, a new fact and the
// fields on a sheet, an erasure asked once, the proposals decided, and a
// brain that is off said as its reason.

use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::view::PAGE_TITLE_KEY;
use systemprompt_ui_phone::{Destination, Intent, Screen};
use systemprompt_ui_sections::brain::{
    BrainAnswer, BrainRequest, Done, FactAct, FactFilter, FactStatus, Over, Ruling, answer,
};
use systemprompt_ui_sections::row::RowRef;

use crate::scenes::brain::{
    brain, brain_disabled, brain_fact, brain_failed, brain_loading, brain_review,
};
use systemprompt_ui_phone::view::CREATE_KEY;

use crate::support::{
    COMPACT, assert_labelled, assert_touch, find, has, run, settle, signed_in, tap, words,
};

fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

#[test]
fn the_drawer_opens_the_brain_which_reads_and_shows_it_is_loading() {
    let (state, _) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    assert!(
        rt.state
            .admitted
            .destinations()
            .contains(&Destination::Brain),
        "the drawer lists it"
    );
    rt.update(|s, _| s.go(Destination::Brain));
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Brain);
    assert_eq!(rt.state.sent, vec![Intent::Brain(BrainRequest::Read)]);
    assert!(has(&rt, "brain-loading"), "a skeleton while it reads");
    assert_eq!(find(&rt, PAGE_TITLE_KEY).label.as_deref(), Some("Brain"));
}

#[test]
fn the_facts_are_rows_with_their_status_and_touch_sized_in_both_themes() {
    for dark in [false, true] {
        let rt = run(brain(), COMPACT, dark);
        assert_touch(&rt);
        assert_labelled(&rt);
        let label = find(&rt, "fact-f3").label.unwrap_or_default();
        assert!(
            label.contains("Platform owns the deploy pipeline") && label.contains("Disputed"),
            "the row says the fact and its status: {label}"
        );
        assert!(
            has(&rt, "fact-f3-status"),
            "the status is a mark and a word"
        );
        assert!(!has(&rt, "brain-more"), "nothing older to ask for");
    }
}

#[test]
fn a_fact_opens_on_its_own_page_and_back_closes_it() {
    let mut rt = run(brain(), COMPACT, false);
    rt.update(|s, _| s.sent.clear());
    tap(&mut rt, "fact-f2");
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Fact("f2".to_owned()));
    assert_eq!(
        rt.state.sent,
        vec![Intent::Brain(BrainRequest::Open(at("f2")))]
    );
    let said = words(&rt);
    assert!(
        said.contains("Atlas ships behind a feature flag"),
        "the page says the fact while it reads the rest: {said}"
    );
    assert_touch(&rt);
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Brain);
    assert!(rt.state.brain.opened.is_none());
    assert_eq!(
        rt.state.sent.last(),
        Some(&Intent::Brain(BrainRequest::Close))
    );
}

#[test]
fn the_filter_is_chosen_on_a_sheet_and_narrows_the_read() {
    let mut rt = run(brain(), COMPACT, false);
    rt.update(|s, _| s.sent.clear());
    tap(&mut rt, "brain-filter");
    settle(&mut rt);
    assert_eq!(rt.state.brain.over, Some(Over::Filter));
    assert_touch(&rt);
    assert_labelled(&rt);
    tap(&mut rt, "brain-over-disputed");
    settle(&mut rt);
    let wanted = FactFilter {
        statuses: vec![FactStatus::Disputed],
        ..FactFilter::default()
    };
    assert_eq!(
        rt.state.sent,
        vec![Intent::Brain(BrainRequest::Narrow(wanted))]
    );
    assert_eq!(rt.state.brain.over, Some(Over::Filter), "it stays up");
    tap(&mut rt, "brain-over-done");
    settle(&mut rt);
    assert_eq!(rt.state.brain.over, None);
}

#[test]
fn a_dispute_asks_its_reason_on_a_sheet_before_it_is_sent() {
    let mut rt = run(brain_fact(), COMPACT, false);
    rt.update(|s, _| s.sent.clear());
    tap(&mut rt, "brain-act-dispute");
    settle(&mut rt);
    assert_eq!(rt.state.brain.over, Some(Over::Reason(FactAct::Dispute)));
    assert_touch(&rt);
    tap(&mut rt, "brain-reason-send");
    settle(&mut rt);
    assert!(
        rt.state.sent.is_empty(),
        "no reason, nothing sent: {:?}",
        rt.state.sent
    );
    rt.update(|s, _| s.brain.reason = TextEdit::new("It renews in April"));
    tap(&mut rt, "brain-reason-send");
    settle(&mut rt);
    assert_eq!(
        rt.state.sent,
        vec![Intent::Brain(BrainRequest::Act {
            fact: at("f1"),
            act: FactAct::Dispute,
            reason: "It renews in April".to_owned(),
        })]
    );
    rt.update(|s, _| answer(s, BrainAnswer::Done(Done::Acted(FactAct::Dispute))));
    settle(&mut rt);
    assert_eq!(rt.state.brain.over, None);
    assert!(has(&rt, "brain-notice"), "what was done is said");
}

#[test]
fn an_erasure_is_asked_once_and_takes_the_page_with_the_fact() {
    let mut rt = run(brain_fact(), COMPACT, false);
    rt.update(|s, _| s.sent.clear());
    assert_touch(&rt);
    tap(&mut rt, "brain-erase");
    settle(&mut rt);
    assert_eq!(rt.state.brain.over, Some(Over::Erase));
    assert!(has(&rt, "brain-erase-ask-confirm"), "a centred question");
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    assert_eq!(rt.state.brain.over, None, "back puts the question away");
    assert_eq!(rt.state.routes.top(), &Screen::Fact("f1".to_owned()));
    assert_eq!(rt.state.sent.len(), 0);
    tap(&mut rt, "brain-erase");
    settle(&mut rt);
    tap(&mut rt, "brain-erase-ask-confirm");
    settle(&mut rt);
    assert_eq!(
        rt.state.sent,
        vec![Intent::Brain(BrainRequest::Erase(at("f1")))]
    );
    rt.update(|s, _| answer(s, BrainAnswer::Done(Done::Erased(at("f1")))));
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Brain, "its page leaves");
    assert!(!has(&rt, "fact-f1"), "and its row");
}

#[test]
fn a_new_fact_is_typed_on_a_sheet_and_refused_until_it_reads() {
    let mut rt = run(brain(), COMPACT, false);
    rt.update(|s, _| s.sent.clear());
    tap(&mut rt, CREATE_KEY);
    settle(&mut rt);
    assert_eq!(rt.state.brain.over, Some(Over::Enter));
    assert_touch(&rt);
    assert_labelled(&rt);
    tap(&mut rt, "brain-enter-send");
    settle(&mut rt);
    assert!(rt.state.sent.is_empty() && rt.state.brain.draft_problem.is_some());
    rt.update(|s, _| {
        s.brain.kind = TextEdit::new("decision");
        s.brain.subject = TextEdit::new("client:acme");
        s.brain.fields = TextEdit::new("statement: Acme pays net 30");
    });
    tap(&mut rt, "brain-enter-send");
    settle(&mut rt);
    assert!(
        matches!(
            rt.state.sent.as_slice(),
            [Intent::Brain(BrainRequest::Enter(draft))] if draft.subject.id == "acme"
        ),
        "{:?}",
        rt.state.sent
    );
}

#[test]
fn a_proposal_is_decided_from_its_card() {
    let mut rt = run(brain_review(), COMPACT, false);
    rt.update(|s, _| s.sent.clear());
    assert_touch(&rt);
    assert_labelled(&rt);
    tap(&mut rt, "proposal-p1-approve");
    settle(&mut rt);
    assert_eq!(
        rt.state.sent,
        vec![Intent::Brain(BrainRequest::Decide {
            proposal: at("p1"),
            verdict: Ruling::Approve,
        })]
    );
}

#[test]
fn a_brain_that_is_off_is_its_reason_and_a_failed_read_offers_a_retry() {
    let rt = run(brain_disabled(), COMPACT, false);
    assert!(has(&rt, "brain-refused") && !has(&rt, CREATE_KEY));
    assert_labelled(&rt);
    let mut rt = run(brain_failed(), COMPACT, false);
    assert_touch(&rt);
    rt.update(|s, _| s.sent.clear());
    tap(&mut rt, "brain-retry");
    settle(&mut rt);
    assert_eq!(rt.state.sent, vec![Intent::Brain(BrainRequest::Read)]);
    let rt = run(brain_loading(), COMPACT, true);
    assert_labelled(&rt);
}

#[test]
fn the_bar_holds_the_plus_and_the_search_is_one_quiet_touch_high_field() {
    let rt = run(brain(), COMPACT, false);
    assert!(has(&rt, CREATE_KEY) && !has(&rt, "brain-add"));
    assert_eq!(
        find(&rt, CREATE_KEY).label.as_deref(),
        Some("Add a fact"),
        "the plus says what it makes"
    );
    let search = find(&rt, "brain-search-row").rect;
    let drive = run(crate::scenes::drive::drive(), COMPACT, false);
    let other = find(&drive, "drive-search-row").rect;
    assert!(
        (search[3] - other[3]).abs() < 1.0,
        "the search is as high as the Drive's: {search:?} beside {other:?}"
    );
    let rt = run(brain_review(), COMPACT, false);
    assert!(!has(&rt, CREATE_KEY), "nothing is added from the review");
}
