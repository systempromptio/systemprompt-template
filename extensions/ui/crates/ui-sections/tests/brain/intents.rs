// Every press of the Brain that reads or shows: what it draws at once and
// what it asks the host.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::brain::{
    BrainIntent as I, BrainLoad, BrainProblem, BrainRequest as R, BrainTab, FactFilter, FactStatus,
    Over, enter,
};

use super::{Fake, at, three};

#[test]
fn entering_reads_again_from_the_list() {
    let mut fake = Fake::opened();
    fake.state.over = Some(Over::Filter);
    fake.state.failed = Some(BrainProblem::Unreachable);
    enter(&mut fake, Locale::Fr);
    assert_eq!(fake.asked, [R::Read]);
    assert_eq!(fake.state.locale, Locale::Fr);
    assert_eq!(fake.state.opened, None);
    assert_eq!(fake.state.over, None);
    assert_eq!(fake.state.failed, None);
}

#[test]
fn a_listed_fact_opens_and_an_unlisted_one_does_not() {
    let mut fake = Fake::read(three(), false);
    assert_eq!(fake.press(I::Open(at("b"))), [R::Open(at("b"))]);
    let open = fake.state.opened.clone().map(|open| (open.id, open.row));
    assert_eq!(open, Some((at("b"), None)));
    assert_eq!(
        fake.state.open_row().map(|row| row.id.clone()),
        Some(at("b")),
        "the listed row stands until the fact is read"
    );
    assert_eq!(fake.press(I::Open(at("nowhere"))), []);
    assert_eq!(fake.press(I::Close), [R::Close]);
    assert_eq!(fake.press(I::Close), []);
}

#[test]
fn a_status_toggled_narrows_the_read_and_the_list_loads_under_it() {
    let mut fake = Fake::read(three(), true);
    assert_eq!(fake.press(I::ChooseFilter), []);
    assert_eq!(fake.state.over, Some(Over::Filter));
    fake.press(I::ToggleStatus(FactStatus::Stale));
    let asked = fake.press(I::ToggleStatus(FactStatus::Candidate));
    let filter = FactFilter {
        statuses: vec![FactStatus::Candidate, FactStatus::Stale],
        ..FactFilter::default()
    };
    assert_eq!(
        asked,
        [R::Narrow(filter)],
        "in the order statuses are listed"
    );
    assert_eq!(fake.state.load(), BrainLoad::Loading);
    assert_eq!(fake.state.over, Some(Over::Filter), "the choices stay up");
    assert!(fake.state.narrowed());
    fake.press(I::Dismiss);
    assert_eq!(fake.state.over, None);
    assert_eq!(
        fake.press(I::ClearFilter),
        [R::Narrow(FactFilter::default())]
    );
    assert_eq!(fake.press(I::ClearFilter), [], "nothing left to clear");
}

#[test]
fn search_takes_the_field_on_submit_and_matches_statement_subject_and_kind() {
    let mut fake = Fake::read(three(), false);
    fake.state.search.text = "  FACT B ".to_owned();
    assert_eq!(fake.listed().len(), 3);
    assert_eq!(fake.press(I::Search), []);
    assert_eq!(fake.listed(), ["b"]);
    fake.state.search.text = "client:c".to_owned();
    fake.press(I::Search);
    assert_eq!(fake.listed(), ["c"]);
    fake.state.search.text = "Decision".to_owned();
    fake.press(I::Search);
    assert_eq!(fake.listed().len(), 3);
    fake.press(I::ClearSearch);
    assert_eq!(fake.state.search.text, "");
    assert!(!fake.state.narrowed());
}

#[test]
fn more_facts_are_asked_for_once_and_only_while_some_remain() {
    let mut fake = Fake::read(three(), true);
    assert_eq!(fake.press(I::More), [R::More]);
    assert!(fake.state.reading_more);
    assert_eq!(fake.press(I::More), []);
    let mut done = Fake::read(three(), false);
    assert_eq!(done.press(I::More), []);
}

#[test]
fn the_tab_changes_what_is_listed_and_asks_nothing() {
    let mut fake = Fake::read(three(), false);
    assert_eq!(fake.press(I::Tab(BrainTab::Review)), []);
    assert_eq!(fake.state.tab, BrainTab::Review);
}

#[test]
fn refresh_forgets_the_failure_and_reads() {
    let mut fake = Fake::read(three(), false);
    fake.state.failed = Some(BrainProblem::Unreachable);
    assert_eq!(fake.press(I::Refresh), [R::Read]);
    assert_eq!(fake.state.failed, None);
}
