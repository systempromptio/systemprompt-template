// One schedule on its own pushed page: opened from its row and from a
// route, its status, agent, cadence and next and last run, run now and
// pause or resume sent once, its runs reached through the runs list, and the
// answers, proposals and edits the phone's client has no call for drawn as
// not offered with their reason, sending nothing.

use systemprompt_identifiers::ScheduledJobId;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_phone::{Intent, Screen};

use crate::scenes;
use crate::support::{COMPACT, assert_labelled, assert_touch, find, has, run, settle, tap, words};

fn opened(id: &str) -> systemprompt_ui_phone::PhoneState {
    let mut state = scenes::schedules();
    state.open_schedule(ScheduledJobId::new(id));
    state
}

#[test]
fn a_row_opens_its_schedule_over_the_list() {
    let mut rt = run(scenes::schedules(), COMPACT, false);
    tap(&mut rt, "schedule-s1");
    settle(&mut rt);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::Schedule(ScheduledJobId::new("s1"))
    );
    assert_eq!(rt.state.routes.root(), &Screen::Schedules);
    assert!(rt.state.back(), "back pops the schedule's page");
    assert_eq!(rt.state.routes.top(), &Screen::Schedules);
}

#[test]
fn the_page_says_what_the_schedule_is() {
    let rt = run(opened("s1"), COMPACT, false);
    let cadence = find(&rt, "schedule-cadence").label.unwrap_or_default();
    assert!(
        cadence.contains("Every day at 06:00 UTC") && cadence.contains("0 6 * * *"),
        "{cadence}"
    );
    let state = find(&rt, "schedule-status").label.unwrap_or_default();
    assert!(state.contains("Active"), "{state}");
    let next = find(&rt, "schedule-next").label.unwrap_or_default();
    assert!(next.contains("1 Dec 2026, 06:00 UTC"), "{next}");
    assert!(has(&rt, "schedule-agent") && has(&rt, "schedule-last"));
    assert!(
        has(&rt, "schedule-fired"),
        "the run it just started can be opened"
    );
    assert_labelled(&rt);
    assert_touch(&rt);
}

#[test]
fn run_now_and_pause_are_sent_once() {
    let mut rt = run(opened("s1"), COMPACT, false);
    tap(&mut rt, "schedule-detail-run");
    tap(&mut rt, "schedule-detail-pause");
    let id = ScheduledJobId::new("s1");
    assert!(rt.state.sent.contains(&Intent::RunScheduleNow(id.clone())));
    assert!(rt.state.sent.contains(&Intent::PauseSchedule(id)));
    rt.update(|s, _| s.schedules.rows[0].changing = true);
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "schedule-detail-run");
    let fired = Intent::RunScheduleNow(ScheduledJobId::new("s1"));
    let times = rt.state.sent.iter().filter(|sent| **sent == fired).count();
    assert_eq!(times, 1, "a change in flight is not sent again");
}

#[test]
fn a_paused_schedule_says_why_and_offers_resume() {
    let mut rt = run(opened("s2"), COMPACT, false);
    let state = find(&rt, "schedule-status").label.unwrap_or_default();
    assert!(state.contains("Paused after repeated failures"), "{state}");
    let next = find(&rt, "schedule-next").label.unwrap_or_default();
    assert!(next.contains("No run planned"), "{next}");
    tap(&mut rt, "schedule-detail-resume");
    assert!(
        rt.state
            .sent
            .contains(&Intent::ResumeSchedule(ScheduledJobId::new("s2")))
    );
}

#[test]
fn its_runs_are_found_in_the_runs_list() {
    let mut rt = run(opened("s1"), COMPACT, false);
    tap(&mut rt, "schedule-all-runs");
    settle(&mut rt);
    assert_eq!(rt.state.routes.root(), &Screen::Runs);
    assert!(rt.state.sent.contains(&Intent::Refresh(Screen::Runs)));
}

#[test]
fn what_the_client_cannot_do_is_not_offered_with_its_reason() {
    let mut rt = run(opened("s1"), COMPACT, false);
    for key in [
        "schedule-runs",
        "schedule-answer",
        "schedule-proposal",
        "schedule-edit",
        "schedule-delete",
    ] {
        let why = find(&rt, &format!("{key}-why")).label.unwrap_or_default();
        assert!(
            why.starts_with("Not offered on the phone yet:"),
            "{key}: {why}"
        );
        let before = rt.state.sent.len();
        tap(&mut rt, &format!("{key}-press"));
        assert_eq!(rt.state.sent.len(), before, "{key} sends nothing");
    }
    assert_eq!(
        rt.state.routes.top(),
        &Screen::Schedule(ScheduledJobId::new("s1"))
    );
}

#[test]
fn a_route_names_a_schedule_and_a_gone_one_says_so() {
    let mut state = scenes::schedules();
    state.routes.reset(Screen::Home);
    assert!(state.open_route("schedules/s9"));
    assert_eq!(
        state.routes.top(),
        &Screen::Schedule(ScheduledJobId::new("s9"))
    );
    assert_eq!(state.routes.root(), &Screen::Schedules);
    let rt = run(state, COMPACT, false);
    let said = words(&rt);
    assert!(
        said.contains("This schedule is no longer listed."),
        "{said}"
    );
}

#[test]
fn the_page_is_drawn_in_the_chosen_language() {
    let mut state = opened("s1");
    state.locale = Locale::Es;
    let rt = run(state, COMPACT, false);
    let said = words(&rt);
    assert!(
        said.contains("Ejecutar ahora") && said.contains("Cambios propuestos"),
        "{said}"
    );
}
