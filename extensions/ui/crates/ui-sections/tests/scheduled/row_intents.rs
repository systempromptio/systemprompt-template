// A change to one routine: asked of the host and drawn ahead of its answer.

use systemprompt_ui_sections::scheduled::model::RoutineState;
use systemprompt_ui_sections::scheduled::{
    ScheduledIntent as I, ScheduledPage, ScheduledRequest as R,
};

use super::{Fake, at};

#[test]
fn pause_is_drawn_at_once_and_asked_of_the_host() {
    let mut fake = Fake::read(&["a"]);
    let asked = fake.press(I::Pause(at("a")));
    assert!(matches!(&asked[..], [R::SetEnabled { id, on: false, .. }] if *id == at("a")));
    assert_eq!(fake.state_of("a"), Some(RoutineState::Paused));
}

#[test]
fn resume_and_the_switch_follow_what_is_drawn() {
    let mut fake = Fake::read(&["a"]);
    fake.press(I::ToggleEnabled(at("a")));
    assert_eq!(fake.state_of("a"), Some(RoutineState::Paused));
    let asked = fake.press(I::ToggleEnabled(at("a")));
    assert!(matches!(&asked[..], [R::SetEnabled { on: true, .. }]));
    assert_eq!(fake.state_of("a"), Some(RoutineState::Active));
    fake.press(I::Pause(at("a")));
    let asked = fake.press(I::Resume(at("a")));
    assert!(matches!(&asked[..], [R::SetEnabled { on: true, .. }]));
    assert_eq!(fake.state_of("a"), Some(RoutineState::Active));
}

#[test]
fn the_selection_is_paused_and_resumed_together() {
    let mut fake = Fake::read(&["a", "b"]);
    fake.press(I::SelectAll);
    let asked = fake.press(I::PauseSelected);
    assert_eq!(asked.len(), 2);
    assert_eq!(fake.state_of("a"), Some(RoutineState::Paused));
    assert_eq!(fake.state_of("b"), Some(RoutineState::Paused));
    assert_eq!(fake.state.selected, Vec::new());
    fake.press(I::SelectAll);
    let asked = fake.press(I::ResumeSelected);
    assert_eq!(asked.len(), 2);
    assert!(
        asked
            .iter()
            .all(|r| matches!(r, R::SetEnabled { on: true, .. }))
    );
    assert_eq!(fake.state_of("b"), Some(RoutineState::Active));
}

#[test]
fn a_duplicate_is_named_a_copy_of_its_routine() {
    let mut fake = Fake::read(&["a"]);
    let asked = fake.press(I::Duplicate(at("a")));
    assert!(
        matches!(&asked[..], [R::Duplicate { id, name, .. }] if *id == at("a") && name == "Task a (copy)")
    );
    assert_eq!(fake.press(I::Duplicate(at("gone"))), Vec::new());
}

#[test]
fn a_confirmed_delete_hides_the_routine_and_leaves_its_page() {
    let mut fake = Fake::read(&["a", "b"]);
    fake.press(I::Open(at("a")));
    fake.press(I::AskDelete(at("a")));
    let asked = fake.press(I::ConfirmDelete);
    assert!(matches!(&asked[..], [R::Delete { id, .. }] if *id == at("a")));
    assert_eq!(fake.state_of("a"), None);
    assert_eq!(fake.state.page, ScheduledPage::List);
    assert_eq!(fake.state.confirm, None);
}

#[test]
fn run_now_marks_the_routine_busy_and_asks_once_it_is_known() {
    let mut fake = Fake::read(&["a"]);
    assert_eq!(fake.press(I::RunNow(at("a"))), vec![R::RunNow(at("a"))]);
    assert_eq!(fake.state.launching, Some(at("a")));
    assert_eq!(fake.state.detail_of(&at("a")).map(|d| d.busy), Some(true));
    let mut other = Fake::read(&["a"]);
    assert_eq!(other.press(I::RunNow(at("gone"))), Vec::new());
    assert_eq!(other.state.launching, None);
}

#[test]
fn move_here_and_edit_are_asked_of_the_host() {
    let mut fake = Fake::read(&["a"]);
    let asked = fake.press(I::MoveHere(at("a")));
    assert!(matches!(&asked[..], [R::MoveHere { id, .. }] if *id == at("a")));
    assert_eq!(
        fake.press(I::Edit(at("a"))),
        vec![R::Compose(Some(at("a")))]
    );
}

#[test]
fn opening_a_routine_shows_its_page_and_reads_its_facts() {
    let mut fake = Fake::read(&["a"]);
    assert_eq!(fake.press(I::Open(at("a"))), vec![R::Detail(at("a"))]);
    assert_eq!(fake.state.page, ScheduledPage::Detail(at("a")));
    assert_eq!(fake.state.detail().map(|d| d.routine.id), Some(at("a")));
}

#[test]
fn a_press_on_a_row_closes_the_open_menu() {
    let mut fake = Fake::read(&["a"]);
    fake.press(I::ToggleMenu(at("a")));
    fake.press(I::Pause(at("a")));
    assert_eq!(fake.state.menu, None);
}

#[test]
fn every_change_goes_out_under_its_own_ticket() {
    let mut fake = Fake::read(&["a", "b"]);
    let first = fake.press(I::Pause(at("a")));
    let second = fake.press(I::Pause(at("b")));
    let (one, two) = (
        first.first().and_then(super::ticket_of),
        second.first().and_then(super::ticket_of),
    );
    assert!(one.is_some() && two.is_some());
    assert_ne!(one, two);
}
