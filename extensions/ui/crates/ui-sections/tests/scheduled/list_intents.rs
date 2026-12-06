// The list's own presses: tabs, filters, search, sort, menus, selection.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::multiselect::Pick;
use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_sections::scheduled::model::{DeleteAsk, RoutineSort, ScheduledTab};
use systemprompt_ui_sections::scheduled::{
    ScheduledIntent as I, ScheduledNotice, ScheduledNoticeTitle, ScheduledPage, ScheduledProblem,
    ScheduledRequest as R, enter,
};

use super::{Fake, at, row};

#[test]
fn entering_reads_and_starts_one_watch() {
    let mut fake = Fake::default();
    enter(&mut fake, Locale::Fr);
    enter(&mut fake, Locale::Fr);
    assert_eq!(fake.asked, vec![R::Read, R::Watch, R::Read]);
    assert_eq!(fake.state.locale, Locale::Fr);
    assert_eq!(fake.state.credentials.locale, Locale::Fr);
}

#[test]
fn a_tab_shown_drops_the_selection() {
    let mut fake = Fake::read(&["a"]);
    fake.press(I::ToggleSelect(at("a")));
    assert_eq!(fake.press(I::ShowTab(ScheduledTab::Paused)), Vec::new());
    assert_eq!(fake.state.tab, ScheduledTab::Paused);
    assert_eq!(fake.state.selected, Vec::new());
}

#[test]
fn the_filters_are_kept_as_picked() {
    let mut fake = Fake::read(&["a"]);
    let states = Pick::Some(vec!["paused".to_owned()]);
    let owners = Pick::Some(vec!["This computer".to_owned()]);
    fake.press(I::PickStates(states.clone()));
    fake.press(I::PickOwners(owners.clone()));
    assert_eq!(fake.state.states, states);
    assert_eq!(fake.state.owners, owners);
}

#[test]
fn search_takes_the_field_and_clear_empties_both() {
    let mut fake = Fake::read(&["a"]);
    fake.state.search = TextEdit::new("digest");
    fake.press(I::Search);
    assert_eq!(fake.state.query, "digest");
    assert_eq!(fake.state.list().search, "digest");
    fake.press(I::ClearSearch);
    assert_eq!(fake.state.query, "");
    assert_eq!(fake.state.search.text, "");
}

#[test]
fn sorting_the_same_column_turns_it_round_and_another_starts_forward() {
    let mut fake = Fake::read(&["a"]);
    fake.press(I::SortBy(RoutineSort::Name));
    assert!(fake.state.order.descending);
    fake.press(I::SortBy(RoutineSort::NextRun));
    assert_eq!(fake.state.order.by, RoutineSort::NextRun);
    assert!(!fake.state.order.descending);
}

#[test]
fn new_task_asks_the_host_for_a_form() {
    let mut fake = Fake::read(&["a"]);
    assert_eq!(fake.press(I::NewTask), vec![R::Compose(None)]);
    assert_eq!(fake.state.page, ScheduledPage::List);
}

#[test]
fn retry_forgets_the_failure_syncs_and_reads() {
    let mut fake = Fake::default();
    fake.state.failed = Some(ScheduledProblem::Store);
    assert_eq!(fake.press(I::Retry), vec![R::Sync, R::Read, R::Watch]);
    assert_eq!(fake.state.failed, None);
    assert_eq!(fake.press(I::Retry), vec![R::Sync, R::Read]);
}

#[test]
fn a_row_menu_opens_closes_and_moves() {
    let mut fake = Fake::read(&["a", "b"]);
    fake.press(I::ToggleMenu(at("a")));
    assert_eq!(fake.state.menu, Some(at("a")));
    fake.press(I::ToggleMenu(at("b")));
    assert_eq!(fake.state.menu, Some(at("b")));
    fake.press(I::ToggleMenu(at("b")));
    assert_eq!(fake.state.menu, None);
    fake.press(I::ToggleMenu(at("a")));
    fake.press(I::CloseMenu);
    assert_eq!(fake.state.menu, None);
}

#[test]
fn a_delete_asked_can_be_called_off() {
    let mut fake = Fake::read(&["a"]);
    fake.press(I::AskDelete(at("a")));
    assert_eq!(fake.state.confirm, Some(DeleteAsk::One(at("a"))));
    assert_eq!(fake.press(I::CancelDelete), Vec::new());
    assert_eq!(fake.state.confirm, None);
    assert_eq!(fake.state.shown().len(), 1);
}

#[test]
fn selection_toggles_takes_every_visible_row_and_clears() {
    let mut fake = Fake::default();
    let mut theirs = row("b");
    theirs.mine = false;
    fake.hear(systemprompt_ui_sections::scheduled::ScheduledAnswer::Rows(
        vec![row("a"), theirs, row("c")],
    ));
    fake.press(I::ToggleSelect(at("a")));
    fake.press(I::ToggleSelect(at("a")));
    assert_eq!(fake.state.selected, Vec::new());
    fake.press(I::SelectAll);
    assert_eq!(fake.state.selected, vec![at("a"), at("c")]);
    fake.press(I::ClearSelection);
    assert_eq!(fake.state.selected, Vec::new());
}

#[test]
fn deleting_the_selection_sends_one_delete_each_and_hides_them() {
    let mut fake = Fake::read(&["a", "b", "c"]);
    fake.press(I::ToggleSelect(at("a")));
    fake.press(I::ToggleSelect(at("c")));
    fake.press(I::AskDeleteSelected);
    assert_eq!(fake.state.confirm, Some(DeleteAsk::Selected));
    let asked = fake.press(I::ConfirmDelete);
    assert!(
        matches!(&asked[..], [R::Delete { id: a, .. }, R::Delete { id: c, .. }] if *a == at("a") && *c == at("c"))
    );
    assert_eq!(fake.state.shown().len(), 1);
    assert_eq!(fake.state.selected, Vec::new());
}

#[test]
fn back_from_a_detail_is_the_list() {
    let mut fake = Fake::read(&["a"]);
    fake.press(I::Open(at("a")));
    fake.press(I::Back);
    assert_eq!(fake.state.page, ScheduledPage::List);
}

#[test]
fn runs_are_the_hosts_to_show() {
    let mut fake = Fake::read(&["a"]);
    assert_eq!(fake.press(I::OpenRun(at("r1"))), vec![R::OpenRun(at("r1"))]);
    assert_eq!(fake.press(I::AllRuns(at("a"))), vec![R::ShowRuns(at("a"))]);
}

#[test]
fn a_notice_is_gone_once_the_person_acts() {
    let mut fake = Fake::read(&["a"]);
    fake.state.notice = Some(ScheduledNotice {
        title: ScheduledNoticeTitle::NotRun,
        problem: ScheduledProblem::Cloud,
    });
    fake.press(I::CloseMenu);
    assert_eq!(fake.state.notice, None);
}
