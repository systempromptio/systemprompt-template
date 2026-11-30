// The runs list and one run: rows with their state, the log in order, a
// cancel that asks once and shows in flight, steering, a finished run.

use systemprompt_ui_phone::model::{Connection, EventLine, ListPhase};
use systemprompt_ui_phone::{Intent, Screen};

use crate::support::{
    COMPACT, find, has, minutes_ago, run, run_row, settle, signed_in, tap, words,
};

fn listed() -> systemprompt_ui_phone::PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Runs);
    state.runs.phase = ListPhase::Content;
    state.runs.rows = vec![run_row("r1", 2), run_row("r2", 90)];
    state.runs.has_more = true;
    state
}

fn opened() -> systemprompt_ui_phone::PhoneState {
    let mut state = listed();
    state.routes.push(Screen::Run("r1".to_owned()));
    state.run.id = "r1".to_owned();
    state.run.phase = ListPhase::Content;
    state.run.header = Some(run_row("r1", 2));
    state.run.events = vec![
        EventLine {
            seq: 1,
            kind: "Step".to_owned(),
            text: "plan".to_owned(),
            at: minutes_ago(3),
        },
        EventLine {
            seq: 2,
            kind: "Message".to_owned(),
            text: "Done".to_owned(),
            at: minutes_ago(2),
        },
    ];
    state
}

#[test]
fn rows_show_their_state_and_open_the_run() {
    let mut rt = run(listed(), COMPACT, false);
    let label = find(&rt, "run-r1").label.unwrap_or_default();
    assert!(
        label.contains("Running") && label.contains("updated 30 Nov 2026, 08:58 UTC"),
        "{label}"
    );
    assert!(words(&rt).contains("2 min ago"));
    assert!(has(&rt, "more-runs"));
    tap(&mut rt, "run-r1");
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Run("r1".to_owned()));
    assert!(rt.state.sent.contains(&Intent::OpenRun("r1".to_owned())));
}

#[test]
fn the_log_lists_events_in_order_with_absolute_time_in_labels() {
    let rt = run(opened(), COMPACT, false);
    let first = find(&rt, "event-1");
    let second = find(&rt, "event-2");
    assert!(first.rect[1] < second.rect[1], "the log is in order");
    assert!(
        second
            .label
            .unwrap_or_default()
            .contains("30 Nov 2026, 08:58 UTC")
    );
    let facts = find(&rt, "run-facts").label.unwrap_or_default();
    assert!(facts.contains("Started 30 Nov 2026, 08:48 UTC"), "{facts}");
}

#[test]
fn cancel_asks_once_then_shows_in_flight() {
    let mut rt = run(opened(), COMPACT, false);
    tap(&mut rt, "cancel-run");
    assert!(has(&rt, "cancel-confirm"));
    assert!(!rt.state.sent.contains(&Intent::CancelRun));
    tap(&mut rt, "cancel-run");
    assert!(rt.state.sent.contains(&Intent::CancelRun));
    rt.update(|s, _| s.run.cancelling = true);
    rt.frame(1.0 / 60.0);
    let before = rt.state.sent.len();
    tap(&mut rt, "cancel-run");
    assert_eq!(
        rt.state.sent.len(),
        before,
        "a cancel in flight is not sent again"
    );
}

#[test]
fn steering_sends_the_typed_text() {
    let mut state = opened();
    state.steer =
        systemprompt_ui_phone::components::theme::rune::TextEdit::new("also run the tests");
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "steer-send");
    assert!(
        rt.state
            .sent
            .contains(&Intent::SteerRun("also run the tests".to_owned()))
    );
}

#[test]
fn a_finished_run_has_no_controls_and_a_dropped_stream_shows_the_strip() {
    let mut state = opened();
    state.run.finished = true;
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "run-finished") && !has(&rt, "cancel-run") && !has(&rt, "steer"));
    let mut state = opened();
    state.run.connection = Connection::Reconnecting { attempt: 2 };
    let rt = run(state, COMPACT, false);
    let strip = find(&rt, "connection-strip").label.unwrap_or_default();
    assert!(strip.contains("Reconnecting"), "{strip}");
}

#[test]
fn starting_is_explained_when_the_phone_cannot() {
    let mut state = listed();
    state.runs.start_blocked = Some("Runs cannot be started from the phone.".to_owned());
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "start-blocked"));
}
