// Every press of Governance: what it draws at once and what it asks the host.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::governance::{
    DecisionFilter, GovernanceCapability, GovernanceIntent as I, GovernanceProblem,
    GovernanceRequest as R, enter,
};

use super::{Fake, at, three};

#[test]
fn entering_reads_again_from_the_list() {
    let mut fake = Fake::read(three(), false);
    fake.state.opened = Some(at("a"));
    fake.state.choosing_filter = true;
    fake.state.failed = Some(GovernanceProblem::Unreachable);
    enter(&mut fake, Locale::Nl);
    assert_eq!(fake.asked, [R::Read]);
    assert_eq!(fake.state.locale, Locale::Nl);
    assert_eq!(fake.state.opened, None);
    assert!(!fake.state.choosing_filter);
    assert_eq!(fake.state.failed, None);
}

#[test]
fn a_listed_decision_opens_and_an_unlisted_one_does_not() {
    let mut fake = Fake::read(three(), false);
    assert_eq!(fake.press(I::Open(at("b"))), [R::Open(at("b"))]);
    assert_eq!(fake.state.opened, Some(at("b")));
    assert_eq!(fake.press(I::Open(at("nowhere"))), []);
    assert_eq!(fake.state.opened, Some(at("b")));
    assert_eq!(fake.press(I::Close), [R::Close]);
    assert_eq!(fake.press(I::Close), []);
}

#[test]
fn the_filter_narrows_by_outcome_and_by_the_open_session() {
    let mut fake = Fake::read(three(), false);
    assert_eq!(fake.listed(None), ["a", "b", "c"]);
    assert!(!fake.state.narrowed());
    fake.press(I::ChooseFilter);
    assert!(fake.state.choosing_filter);
    assert_eq!(fake.press(I::Show(DecisionFilter::Allowed)), []);
    assert!(!fake.state.choosing_filter);
    assert_eq!(fake.listed(None), ["a", "c"]);
    fake.press(I::Show(DecisionFilter::Denied));
    assert_eq!(fake.listed(None), ["b"]);
    fake.press(I::Show(DecisionFilter::Session));
    assert_eq!(fake.listed(Some("two")), ["c"]);
    assert_eq!(fake.listed(None), Vec::<String>::new());
    assert!(fake.state.narrowed());
}

#[test]
fn search_takes_the_field_on_submit_and_matches_tool_subject_and_policy() {
    let mut rows = three();
    rows[2].policy = Some("secret-scan".to_owned());
    let mut fake = Fake::read(rows, false);
    fake.state.search.text = "  BASH ".to_owned();
    assert_eq!(fake.listed(None).len(), 3);
    fake.press(I::Search);
    assert_eq!(fake.state.query, "BASH");
    assert_eq!(fake.listed(None), ["b"]);
    fake.state.search.text = "src/a".to_owned();
    fake.press(I::Search);
    assert_eq!(fake.listed(None), ["a"]);
    fake.state.search.text = "Secret".to_owned();
    fake.press(I::Search);
    assert_eq!(fake.listed(None), ["c"]);
    fake.press(I::ClearSearch);
    assert_eq!(fake.state.search.text, "");
    assert_eq!(fake.listed(None).len(), 3);
}

#[test]
fn older_decisions_are_asked_for_once_and_only_while_some_remain() {
    let mut fake = Fake::read(three(), true);
    assert_eq!(fake.press(I::More), [R::Older]);
    assert!(fake.state.reading_older);
    assert_eq!(fake.press(I::More), []);
    let mut done = Fake::read(three(), false);
    assert_eq!(done.press(I::More), []);
}

#[test]
fn a_host_without_rules_or_access_says_so_and_the_next_press_clears_it() {
    let withheld = |capability| GovernanceProblem::Withheld { capability };
    let mut fake = Fake::read(three(), false);
    fake.refuses = Some(withheld(GovernanceCapability::Rules));
    assert_eq!(fake.press(I::OpenRules), [R::Rules(None)]);
    assert_eq!(
        fake.state.notice,
        Some(withheld(GovernanceCapability::Rules))
    );
    assert_eq!(
        fake.press(I::OpenRule(at("0.1"))),
        [R::Rules(Some(at("0.1")))]
    );
    fake.refuses = Some(withheld(GovernanceCapability::Access));
    assert_eq!(fake.press(I::AskAccess(at("b"))), [R::AskAccess(at("b"))]);
    let said = fake.state.notice.clone().map(|p| p.text(Locale::En));
    assert_eq!(
        said.as_deref(),
        Some("Asking for access is not available on this device yet.")
    );
    fake.refuses = None;
    fake.press(I::CloseFilter);
    assert_eq!(fake.state.notice, None);
}

#[test]
fn refresh_forgets_the_failure_and_reads() {
    let mut fake = Fake::read(three(), false);
    fake.state.failed = Some(GovernanceProblem::Unreachable);
    assert_eq!(fake.press(I::Refresh), [R::Read]);
    assert_eq!(fake.state.failed, None);
}
