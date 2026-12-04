// The runs list and one run: rows with their state in words and whole, the
// filter, the start form on its own pushed page (its draft kept when backed
// out of) and what a start came to, the log in order, outputs, a quiet
// cancel that asks once and shows in flight, steering, a finished run.

use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::{Connection, EventLine, ListPhase, RunScope, StartOutcome};
use systemprompt_ui_phone::{HapticKind, Intent, Screen};

use systemprompt_ui_phone::view::CREATE_KEY;

use crate::support::{
    COMPACT, context, find, has, minutes_ago, run, run_row, settle, signed_in, tap, words,
};

fn listed() -> systemprompt_ui_phone::PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Runs);
    state.runs.phase = ListPhase::Content;
    state.runs.rows = vec![run_row(1, 2), run_row(2, 90)];
    state.runs.has_more = true;
    state
}

fn opened() -> systemprompt_ui_phone::PhoneState {
    let mut state = listed();
    state.routes.push(Screen::Run(context(1)));
    state.run.id = Some(context(1));
    state.run.phase = ListPhase::Content;
    state.run.header = Some(run_row(1, 2));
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
    let label = find(&rt, &format!("run-{}", context(1)))
        .label
        .unwrap_or_default();
    assert!(
        label.contains("Running") && label.contains("updated 30 Nov 2026, 08:58 UTC"),
        "{label}"
    );
    let shown = words(&rt);
    assert!(shown.contains("2 min ago"));
    assert!(
        shown.contains("Builder · Running") && !shown.contains("Running · Remote"),
        "a Remote run's row names its state and agent, not its mode: {shown}"
    );
    assert!(
        rt.elements()
            .iter()
            .filter(|e| e.text.as_deref().is_some_and(|t| t.contains("builder")))
            .all(|e| !e.text_cut),
        "no row's secondary text is cut at 390 pt"
    );
    assert!(has(&rt, "more-runs"));
    tap(&mut rt, &format!("run-{}", context(1)));
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Run(context(1)));
    assert!(rt.state.sent.contains(&Intent::OpenRun(context(1))));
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
fn cancel_is_quiet_apart_from_send_asks_once_then_shows_in_flight() {
    let mut rt = run(opened(), COMPACT, false);
    let send = find(&rt, "steer-send");
    let cancel = find(&rt, "cancel-run");
    assert!(
        cancel.rect[1] >= send.rect[1] + send.rect[3] + 1.0,
        "cancel sits apart, below Send"
    );
    assert!(has(&rt, "cancel-heading"));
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
    state.steer = TextEdit::new("also run the tests");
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

#[test]
fn the_filter_is_one_compact_choice_and_an_empty_filter_says_so() {
    let mut state = listed();
    state.runs.rows.clear();
    state.runs.phase = ListPhase::Empty;
    let mut rt = run(state, COMPACT, false);
    assert!(has(&rt, "run-filter") && has(&rt, "filter-all") && has(&rt, "filter-finished"));
    tap(&mut rt, "filter-active");
    assert!(
        rt.state
            .sent
            .contains(&Intent::FilterRuns(RunScope::Active))
    );
    assert_eq!(rt.state.runs.scope, RunScope::Active);
    rt.frame(1.0 / 60.0);
    assert!(words(&rt).contains("No runs match this filter."));
    let before = rt.state.sent.len();
    tap(&mut rt, "filter-active");
    assert_eq!(
        rt.state.sent.len(),
        before,
        "the chosen filter is not sent again"
    );
}

#[test]
fn the_start_form_starts_a_run_once_and_is_felt() {
    let (mut state, platform) = signed_in(COMPACT);
    state.routes.reset(Screen::Runs);
    state.runs.phase = ListPhase::Empty;
    crate::support::with_agents(&mut state, &["builder"]);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, CREATE_KEY);
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::StartRun);
    assert_eq!(Screen::StartRun.key(), "screen-start-run");
    assert!(has(&rt, "start-agent-builder") && has(&rt, "start-mode"));
    rt.update(|s, _| s.start_draft.prompt = TextEdit::new("Upgrade the lockfile"));
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "start-send");
    let start = Intent::StartRun {
        agent: "builder".to_owned(),
        prompt: "Upgrade the lockfile".to_owned(),
        repository: None,
    };
    assert!(rt.state.sent.contains(&start));
    assert_eq!(platform.haptics(), vec![HapticKind::Commit]);
    rt.update(|s, _| s.runs.starting = true);
    rt.frame(1.0 / 60.0);
    let before = rt.state.sent.len();
    tap(&mut rt, "start-send");
    assert_eq!(
        rt.state.sent.len(),
        before,
        "a start in flight is not sent again"
    );
}

#[test]
fn backing_out_of_the_start_form_keeps_its_draft() {
    let mut state = listed();
    crate::support::with_agents(&mut state, &["builder", "writer"]);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, CREATE_KEY);
    settle(&mut rt);
    tap(&mut rt, "start-agent-writer");
    rt.update(|s, _| s.start_draft.prompt = TextEdit::new("Tidy the docs"));
    assert!(rt.state.back(), "back pops the form's page");
    assert_eq!(rt.state.routes.top(), &Screen::Runs);
    settle(&mut rt);
    tap(&mut rt, CREATE_KEY);
    settle(&mut rt);
    assert_eq!(rt.state.start_draft.prompt.text, "Tidy the docs");
    assert_eq!(rt.state.start_draft.agent.as_deref(), Some("writer"));
}

#[test]
fn a_repository_with_a_branch_defaults_to_main() {
    let mut state = listed();
    crate::support::with_agents(&mut state, &["builder"]);
    state.open_start();
    state.start_draft.prompt = TextEdit::new("Fix it");
    state.start_draft.repository = TextEdit::new("https://github.com/acme/app");
    state.start_run();
    assert!(state.outbox.contains(&Intent::StartRun {
        agent: "builder".to_owned(),
        prompt: "Fix it".to_owned(),
        repository: Some(("https://github.com/acme/app".to_owned(), "main".to_owned())),
    }));
}

#[test]
fn an_address_fault_is_said_on_the_form_and_a_start_links_to_its_run() {
    let mut state = listed();
    crate::support::with_agents(&mut state, &["builder"]);
    state.open_start();
    state.start_draft.address_fault = true;
    let rt = run(state, COMPACT, false);
    assert!(words(&rt).contains("Remove the user name or password"));
    let mut state = listed();
    state.runs.started = Some(StartOutcome::Started { run: context(9) });
    let mut rt = run(state, COMPACT, false);
    assert!(has(&rt, "start-started"), "the list shows a start it took");
    rt.update(|s, _| s.open_started());
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Run(context(9)));
}

#[test]
fn a_refused_start_is_said_and_an_unavailable_mode_names_why() {
    let mut state = listed();
    crate::support::with_agents(&mut state, &["builder"]);
    state.open_start();
    state.start_draft.asked = true;
    state.runs.started = Some(StartOutcome::Refused {
        why: "A limit of the instance refused this.".to_owned(),
    });
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "start-refused"));
    let mut state = listed();
    state.runs.start_blocked = Some("Remote runs are not enabled on this instance.".to_owned());
    state.start_run();
    assert!(state.outbox.is_empty(), "an unavailable start is not sent");
}

#[test]
fn a_run_with_no_outputs_says_so() {
    let rt = run(opened(), COMPACT, false);
    assert!(has(&rt, "outputs-heading") && has(&rt, "outputs-empty"));
}

#[test]
fn the_bar_holds_the_plus_that_starts_a_run_and_drops_it_when_a_start_is_blocked() {
    let rt = run(listed(), COMPACT, false);
    assert!(has(&rt, CREATE_KEY) && !has(&rt, "start-run"));
    assert_eq!(find(&rt, CREATE_KEY).label.as_deref(), Some("Start a run"));
    let mut blocked = listed();
    blocked.runs.start_blocked = Some("Remote runs are off on this instance.".to_owned());
    let rt = run(blocked, COMPACT, false);
    assert!(!has(&rt, CREATE_KEY) && has(&rt, "start-blocked"));
}

#[test]
fn the_schedules_bar_holds_the_plus_and_the_page_draws_no_button_of_its_own() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Schedules);
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, CREATE_KEY) && !has(&rt, "scheduled-new"));
    assert_eq!(find(&rt, CREATE_KEY).label.as_deref(), Some("New schedule"));
}
