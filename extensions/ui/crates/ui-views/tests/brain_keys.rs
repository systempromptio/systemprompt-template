use systemprompt_screens::brain::{BrainFailure, Decision, DecisionOutcome};
use systemprompt_ui_views::brain::{
    BrainIntent, BrainLayout, BrainTab, DECIDE_HAPTIC, DisputeReason, FACT_HEADING_KEY,
    RecallAudience, brain_bindings, fact_key, proposal_key, settled_haptic,
};
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::components::theme::rune::{Haptic, HapticOutcome, Key, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::brain_host::{BrainApp, card, settle_decision, view};
use crate::views_support::{BRAND, REGULAR, focused, press, read, run, settle};

fn review() -> BrainApp {
    let mut app = BrainApp::new(BRAND, false, SizeClass::Regular);
    app.page.tab = BrainTab::Review;
    app
}

fn focus(rt: &mut Runtime<BrainApp>, key: &str) {
    rt.update(|_, tx| tx.focus(key.to_owned(), true));
    rt.frame(0.0);
}

#[test]
fn one_key_accepts_and_the_haptics_follow_the_answer() {
    let mut rt = run(review(), view, REGULAR, false);
    focus(&mut rt, &proposal_key("p1"));
    press(&mut rt, Key::Text("a".to_owned()));
    assert!(read(&mut rt, |a| a
        .intents
        .contains(&BrainIntent::Accept(card("p1")))));
    assert_eq!(rt.take_haptics(), vec![DECIDE_HAPTIC]);
    rt.update(|a, tx| settle_decision(a, tx, Ok(())));
    rt.frame(0.0);
    assert_eq!(
        rt.take_haptics(),
        vec![Haptic::Notify(HapticOutcome::Success)]
    );
    assert!(
        read(&mut rt, |a| a.page.queue.open_count() == 1),
        "the accepted card leaves"
    );
}

#[test]
fn one_key_rejects_and_a_refusal_plays_the_error() {
    let mut rt = run(review(), view, REGULAR, false);
    focus(&mut rt, &proposal_key("p2"));
    press(&mut rt, Key::Text("r".to_owned()));
    assert!(read(&mut rt, |a| a
        .intents
        .contains(&BrainIntent::Reject(card("p2")))));
    let _ = rt.take_haptics();
    rt.update(|a, tx| settle_decision(a, tx, Err(BrainFailure::Unreachable)));
    rt.frame(0.0);
    assert_eq!(
        rt.take_haptics(),
        vec![Haptic::Notify(HapticOutcome::Error)]
    );
    assert!(
        read(&mut rt, |a| a.page.queue.open_count() == 2),
        "a refused card stays"
    );
    assert_eq!(
        settled_haptic(DecisionOutcome::Failed(
            Decision::Reject,
            BrainFailure::Conflict
        )),
        Haptic::Notify(HapticOutcome::Error)
    );
}

#[test]
fn a_held_card_takes_no_second_decision() {
    let mut rt = run(review(), view, REGULAR, false);
    focus(&mut rt, &proposal_key("p1"));
    press(&mut rt, Key::Text("a".to_owned()));
    press(&mut rt, Key::Text("r".to_owned()));
    assert_eq!(read(&mut rt, |a| a.intents.len()), 1);
}

#[test]
fn enter_opens_a_fact_on_its_heading_and_escape_comes_back() {
    let mut rt = run(
        BrainApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    focus(&mut rt, &fact_key("f2"));
    press(&mut rt, Key::Enter);
    settle(&mut rt);
    assert_eq!(focused(&rt).as_deref(), Some(FACT_HEADING_KEY));
    press(&mut rt, Key::Escape);
    settle(&mut rt);
    assert!(read(&mut rt, |a| a.page.open.is_none()));
    assert_eq!(focused(&rt).as_deref(), Some(fact_key("f2").as_str()));
}

#[test]
fn every_intent_has_a_key_or_a_palette_entry() {
    let table = brain_bindings();
    let x = || RowRef("x".to_owned());
    let sample = [
        BrainIntent::OpenFact(x()),
        BrainIntent::CloseFact,
        BrainIntent::Accept(x()),
        BrainIntent::Reject(x()),
        BrainIntent::ToggleFilter(x()),
        BrainIntent::ClearFilters,
        BrainIntent::Search,
        BrainIntent::LoadMore,
        BrainIntent::RetryLoad,
        BrainIntent::OpenInstance,
        BrainIntent::Tab(BrainTab::Review),
        BrainIntent::Show(BrainLayout::List),
        BrainIntent::Kinds(Pick::All),
        BrainIntent::OpenKind(x()),
        BrainIntent::AskDispute(x()),
        BrainIntent::Dispute(x(), DisputeReason::Wrong),
        BrainIntent::AddFact,
        BrainIntent::FormKind(x()),
        BrainIntent::SubmitFact,
        BrainIntent::CloseForm,
        BrainIntent::Audience(RecallAudience::Everyone),
        BrainIntent::OpenRecall(x()),
    ];
    for want in sample {
        assert!(
            table
                .iter()
                .any(|b| b.intent(Some(x())).as_ref() == Some(&want)),
            "{want:?}"
        );
    }
}
