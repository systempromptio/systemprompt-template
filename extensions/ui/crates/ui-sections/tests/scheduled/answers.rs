// What the host heard back: reads, changes kept or put back, runs, sync.

use systemprompt_ui_sections::scheduled::model::{RoutineState, ScheduledLoad};
use systemprompt_ui_sections::scheduled::{
    RoutineFacts, ScheduledAnswer as A, ScheduledAsked, ScheduledCapability, ScheduledIntent as I,
    ScheduledNotice, ScheduledNoticeTitle, ScheduledPage, ScheduledProblem, ScheduledRequest as R,
};

use super::{Fake, at, row, ticket_of};

fn refused(asked: ScheduledAsked, problem: ScheduledProblem) -> A {
    A::Refused { asked, problem }
}

#[test]
fn a_read_makes_the_list_ready() {
    let mut fake = Fake::default();
    assert_eq!(fake.state.load(), ScheduledLoad::Loading);
    assert_eq!(fake.hear(A::Rows(vec![row("a")])), Vec::new());
    assert_eq!(fake.state.load(), ScheduledLoad::Ready);
    assert_eq!(fake.state.list().rows.len(), 1);
}

#[test]
fn a_read_drops_what_is_gone_from_the_selection_and_the_page() {
    let mut fake = Fake::read(&["a", "b"]);
    fake.press(I::ToggleSelect(at("a")));
    fake.press(I::ToggleSelect(at("b")));
    fake.press(I::Open(at("a")));
    assert_eq!(fake.hear(A::Rows(vec![row("b")])), Vec::new());
    assert_eq!(fake.state.selected, vec![at("b")]);
    assert_eq!(fake.state.page, ScheduledPage::List);
}

#[test]
fn a_read_under_an_open_detail_reads_its_facts_again() {
    let mut fake = Fake::read(&["a"]);
    fake.press(I::Open(at("a")));
    assert_eq!(fake.hear(A::Rows(vec![row("a")])), vec![R::Detail(at("a"))]);
    fake.hear(A::Detail(Box::new(RoutineFacts {
        id: at("a"),
        prompt: "Summarise the inbox".to_owned(),
        ..RoutineFacts::default()
    })));
    assert_eq!(
        fake.state.detail().map(|d| d.prompt),
        Some("Summarise the inbox".to_owned())
    );
}

#[test]
fn facts_of_another_routine_are_not_drawn() {
    let mut fake = Fake::read(&["a", "b"]);
    fake.press(I::Open(at("b")));
    fake.hear(A::Detail(Box::new(RoutineFacts {
        id: at("a"),
        prompt: "Not this one".to_owned(),
        ..RoutineFacts::default()
    })));
    assert_eq!(fake.state.detail().map(|d| d.prompt), Some(String::new()));
}

#[test]
fn a_kept_change_stays_drawn_until_the_next_read_shows_it() {
    let mut fake = Fake::read(&["a"]);
    let asked = fake.press(I::Pause(at("a")));
    let Some(ticket) = asked.first().and_then(ticket_of) else {
        return assert!(asked.first().and_then(ticket_of).is_some());
    };
    assert_eq!(fake.hear(A::Kept(ticket)), vec![R::Read]);
    assert_eq!(fake.state_of("a"), Some(RoutineState::Paused));
    let mut paused = row("a");
    paused.state = RoutineState::Paused;
    fake.hear(A::Rows(vec![paused]));
    assert_eq!(fake.state.optimism, Vec::new());
    assert_eq!(fake.state_of("a"), Some(RoutineState::Paused));
}

#[test]
fn a_refused_pause_is_put_back_with_its_failure_named() {
    let mut fake = Fake::read(&["a"]);
    let asked = fake.press(I::Pause(at("a")));
    let Some(ticket) = asked.first().and_then(ticket_of) else {
        return assert!(asked.first().and_then(ticket_of).is_some());
    };
    let heard = fake.hear(refused(
        ScheduledAsked::Edit(ticket),
        ScheduledProblem::Store,
    ));
    assert_eq!(heard, vec![R::Read]);
    assert_eq!(fake.state_of("a"), Some(RoutineState::Active));
    assert_eq!(
        fake.state.notice,
        Some(ScheduledNotice {
            title: ScheduledNoticeTitle::NotChanged,
            problem: ScheduledProblem::Store,
        })
    );
}

#[test]
fn a_refused_delete_shows_the_routine_again() {
    let mut fake = Fake::read(&["a"]);
    fake.press(I::AskDelete(at("a")));
    let asked = fake.press(I::ConfirmDelete);
    assert_eq!(fake.state_of("a"), None);
    let Some(ticket) = asked.first().and_then(ticket_of) else {
        return assert!(asked.first().and_then(ticket_of).is_some());
    };
    let withheld = ScheduledProblem::Withheld {
        capability: ScheduledCapability::Delete,
    };
    fake.hear(refused(ScheduledAsked::Edit(ticket), withheld));
    assert_eq!(fake.state_of("a"), Some(RoutineState::Active));
    assert_eq!(fake.state.notice.map(|n| n.problem), Some(withheld));
}

#[test]
fn a_routine_the_host_cannot_run_is_not_drawn_ahead() {
    let mut fake = Fake::default();
    let mut broken = row("a");
    broken.state = RoutineState::Error;
    fake.hear(A::Rows(vec![broken]));
    fake.press(I::Pause(at("a")));
    assert_eq!(fake.state_of("a"), Some(RoutineState::Error));
}

#[test]
fn the_tick_reads_again_only_while_scheduled_is_shown() {
    let mut fake = Fake::read(&["a"]);
    fake.state.watching = true;
    assert_eq!(fake.hear(A::Ticked { shown: false }), Vec::new());
    assert!(!fake.state.watching);
    assert_eq!(
        fake.hear(A::Ticked { shown: true }),
        vec![R::Read, R::Watch]
    );
    assert!(fake.state.watching);
}

#[test]
fn a_sync_pass_says_whether_the_instance_answered() {
    let mut fake = Fake::read(&["a"]);
    fake.state.failed = Some(ScheduledProblem::Store);
    assert_eq!(fake.hear(A::Synced { offline: true }), vec![R::Read]);
    assert_eq!(fake.state.load(), ScheduledLoad::Offline);
    assert_eq!(fake.state.failed, None);
    fake.hear(A::Synced { offline: false });
    assert_eq!(fake.state.load(), ScheduledLoad::Ready);
}

#[test]
fn a_failed_sync_or_read_names_its_cause_until_a_read_answers() {
    let mut fake = Fake::default();
    assert_eq!(
        fake.hear(refused(ScheduledAsked::Sync, ScheduledProblem::Detached)),
        vec![R::Read]
    );
    assert!(matches!(fake.state.load(), ScheduledLoad::Failed { .. }));
    let withheld = ScheduledProblem::Withheld {
        capability: ScheduledCapability::Runs,
    };
    assert_eq!(
        fake.hear(refused(ScheduledAsked::Read, withheld)),
        Vec::new()
    );
    assert!(matches!(fake.state.load(), ScheduledLoad::Refused { .. }));
    fake.hear(A::Rows(Vec::new()));
    assert_eq!(fake.state.load(), ScheduledLoad::Ready);
}

#[test]
fn a_run_started_or_refused_ends_the_busy_state() {
    let mut fake = Fake::read(&["a"]);
    fake.press(I::RunNow(at("a")));
    assert_eq!(fake.hear(A::Launched(at("a"))), vec![R::Read]);
    assert_eq!(fake.state.launching, None);
    fake.press(I::RunNow(at("a")));
    assert_eq!(
        fake.hear(refused(
            ScheduledAsked::Run(at("a")),
            ScheduledProblem::LocalRun
        )),
        Vec::new()
    );
    assert_eq!(fake.state.launching, None);
    assert_eq!(
        fake.state.notice.map(|n| n.title),
        Some(ScheduledNoticeTitle::NotRun)
    );
}

#[test]
fn a_page_or_a_form_the_host_withholds_leaves_a_notice() {
    let mut fake = Fake::read(&["a"]);
    let runs = ScheduledProblem::Withheld {
        capability: ScheduledCapability::Runs,
    };
    fake.hear(refused(ScheduledAsked::Runs, runs));
    assert_eq!(
        fake.state.notice.map(|n| n.title),
        Some(ScheduledNoticeTitle::NotOpened)
    );
    let edit = ScheduledProblem::Withheld {
        capability: ScheduledCapability::Edit,
    };
    fake.hear(refused(ScheduledAsked::Compose, edit));
    assert_eq!(
        fake.state.notice,
        Some(ScheduledNotice {
            title: ScheduledNoticeTitle::NotChanged,
            problem: edit,
        })
    );
    assert_eq!(fake.state.page, ScheduledPage::List);
}

#[test]
fn facts_the_host_could_not_read_leave_the_detail_plain() {
    let mut fake = Fake::read(&["a"]);
    fake.press(I::Open(at("a")));
    fake.hear(A::Detail(Box::new(RoutineFacts {
        id: at("a"),
        agent: "build".to_owned(),
        ..RoutineFacts::default()
    })));
    fake.hear(refused(ScheduledAsked::Detail, ScheduledProblem::Gone));
    assert_eq!(fake.state.detail().map(|d| d.agent), Some(String::new()));
}
