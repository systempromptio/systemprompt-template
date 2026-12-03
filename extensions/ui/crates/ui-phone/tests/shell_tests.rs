// The shell: the drawer and its admitted destinations, the route stack and
// back, the sidebar and the split at Regular, the connection strip.

use systemprompt_identifiers::CallId;
use systemprompt_ui_phone::components::notice::CONNECTION_STRIP_KEY;
use systemprompt_ui_phone::components::theme::rune::{Runtime, TouchPhase};
use systemprompt_ui_phone::model::{Admitted, Connection};
use systemprompt_ui_phone::view::{BACK_KEY, PAGE_TITLE_KEY, TOGGLE_KEY};
use systemprompt_ui_phone::{Intent, PhoneState, Screen};

use crate::scenes;
use crate::support::{
    COMPACT, REGULAR, approval, assert_labelled, assert_touch, find, has, run, settle, signed_in,
    tap, with_approvals, words,
};

#[test]
fn a_root_has_the_drawer_toggle_and_the_drawer_offers_each_admitted_destination() {
    let (state, _) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    assert!(has(&rt, TOGGLE_KEY));
    assert!(!has(&rt, BACK_KEY));
    assert_eq!(find(&rt, PAGE_TITLE_KEY).role, "heading");
    tap(&mut rt, TOGGLE_KEY);
    settle(&mut rt);
    assert!(rt.state.drawer.is_open());
    for key in [
        "new-chat",
        "session-search",
        "nav-approvals",
        "nav-inbox",
        "nav-runs",
        "nav-schedules",
        "nav-documents",
        "nav-remote",
        "nav-preferences",
        "account",
    ] {
        assert!(has(&rt, key), "the drawer has {key}");
    }
    assert_labelled(&rt);
    tap(&mut rt, "nav-approvals");
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Approvals);
    assert!(!rt.state.drawer.is_open());
    assert!(rt.state.sent.contains(&Intent::Refresh(Screen::Approvals)));
}

#[test]
fn the_drawer_offers_only_what_the_instance_admits() {
    let (mut state, _) = signed_in(COMPACT);
    state.admitted = Admitted {
        approvals: true,
        ..Admitted::default()
    };
    state.drawer.open();
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "nav-approvals"));
    let new_chat = find(&rt, "new-chat");
    assert!(!new_chat.focusable, "new chat stays, not pressable");
    assert!(
        new_chat.label.unwrap_or_default().contains("not offered"),
        "and says why"
    );
    for key in ["nav-inbox", "nav-runs", "nav-documents", "nav-preferences"] {
        assert!(!has(&rt, key), "{key} is not admitted");
    }
}

#[test]
fn the_toggle_names_what_waits() {
    let (mut state, _) = signed_in(COMPACT);
    with_approvals(&mut state, vec![approval("a1", 5), approval("a2", 9)]);
    crate::support::with_inbox(
        &mut state,
        vec![crate::support::notice(
            "n1",
            "Run finished",
            "Done",
            3,
            true,
        )],
    );
    let rt = run(state, COMPACT, false);
    let label = find(&rt, TOGGLE_KEY).label.unwrap_or_default();
    assert!(label.contains("3 waiting"), "{label}");
}

#[test]
fn a_pushed_page_has_back_and_back_pops_it() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Approvals);
    with_approvals(&mut state, vec![approval("a1", 5)]);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "approval-a1");
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Approval(CallId::new("a1")));
    assert!(has(&rt, BACK_KEY));
    assert!(!has(&rt, TOGGLE_KEY));
    tap(&mut rt, BACK_KEY);
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Approvals);
    assert!(rt.state.sent.contains(&Intent::CloseApproval));
    rt.update(|s, _| assert!(!s.back(), "nothing to go back from at the root"));
}

#[test]
fn a_drag_from_the_leading_edge_opens_the_drawer_at_a_root() {
    let (state, _) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    let y = 400.0;
    rt.touch(1, TouchPhase::Started, 4.0, y, 0.0);
    for step in 1..=10 {
        let x = 28.0f32.mul_add(step as f32, 4.0);
        rt.touch(1, TouchPhase::Moved, x, y, 0.016 * f64::from(step));
        rt.frame(0.016);
    }
    rt.touch(1, TouchPhase::Ended, 284.0, y, 0.2);
    settle(&mut rt);
    assert!(rt.state.drawer.is_open(), "a long drag opens the drawer");
}

#[test]
fn regular_keeps_the_sidebar_and_puts_a_pushed_page_beside_its_list() {
    let (mut state, _) = signed_in(REGULAR);
    state.routes.reset(Screen::Approvals);
    with_approvals(&mut state, vec![approval("a1", 5)]);
    let mut rt = run(state, REGULAR, false);
    assert!(has(&rt, "sidebar"));
    assert!(!has(&rt, TOGGLE_KEY));
    tap(&mut rt, "approval-a1");
    settle(&mut rt);
    assert!(has(&rt, "split-list") && has(&rt, "split-detail"));
    assert!(has(&rt, "approval-a1"), "the list stays beside the card");
    assert!(has(&rt, "allow"));
}

#[test]
fn the_connection_strip_shows_only_when_not_online() {
    let (state, _) = signed_in(COMPACT);
    let rt = run(state, COMPACT, false);
    assert!(!has(&rt, CONNECTION_STRIP_KEY));
    let (mut state, _) = signed_in(COMPACT);
    state.connection = Connection::Offline;
    let rt = run(state, COMPACT, false);
    let strip = find(&rt, CONNECTION_STRIP_KEY);
    assert_eq!(strip.role, "status");
    assert!(strip.label.unwrap_or_default().contains("Offline"));
}

#[test]
fn every_root_screen_is_labelled_with_touch_sized_controls_in_both_schemes() {
    for dark in [false, true] {
        for screen in [
            Screen::Home,
            Screen::Approvals,
            Screen::Runs,
            Screen::Chat,
            Screen::Inbox,
            Screen::Documents,
            Screen::Preferences,
        ] {
            let (mut state, _) = signed_in(COMPACT);
            with_approvals(&mut state, vec![approval("a1", 5)]);
            crate::support::with_agents(&mut state, &["builder"]);
            state.routes.reset(screen.clone());
            let rt = run(state, COMPACT, dark);
            assert!(has(&rt, screen.key()), "{screen:?} draws its page");
            assert_labelled(&rt);
            assert_touch(&rt);
        }
    }
}

fn open(rt: &mut Runtime<PhoneState>, route: &str) -> bool {
    let mut opened = false;
    rt.update(|s, _| opened = s.open_route(route));
    rt.frame(1.0 / 60.0);
    opened
}

#[test]
fn a_route_opens_its_page_over_its_destination() {
    let (state, _) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    assert!(open(&mut rt, "approvals/request/a1"));
    settle(&mut rt);
    assert_eq!(rt.state.routes.root(), &Screen::Approvals);
    assert_eq!(rt.state.routes.top(), &Screen::Approval(CallId::new("a1")));
    assert!(
        rt.state
            .sent
            .contains(&Intent::OpenApproval(CallId::new("a1")))
    );
    rt.update(|s, _| {
        s.back();
    });
    assert_eq!(rt.state.routes.top(), &Screen::Approvals);
    assert!(open(&mut rt, "inbox/notification/n1"));
    assert!(rt.state.sent.contains(&Intent::MarkRead("n1".to_owned())));
    assert!(!open(&mut rt, "nowhere"));
    rt.update(|s, _| s.admitted = Admitted::default());
    assert!(!open(&mut rt, "runs/run/r1"));
    assert!(!open(&mut rt, "schedules"));
    assert!(open(&mut rt, "home"));
}

#[test]
fn schedules_open_only_when_runs_are_admitted() {
    let (state, _) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    rt.update(|s, _| s.admitted.runs = false);
    assert!(!open(&mut rt, "schedules"));
    rt.update(|s, _| s.admitted.runs = true);
    assert!(open(&mut rt, "schedules"));
    assert_eq!(rt.state.routes.root(), &Screen::Schedules);
}

#[test]
fn a_route_waits_for_a_sign_in_and_reduced_motion_and_keyboard_come_from_the_host() {
    let (mut state, _) = crate::support::phone(COMPACT);
    assert!(!state.open_route("inbox"));
    state.set_reduced_motion(true);
    assert!(state.reduced_motion);
    state.set_keyboard_duration(0.25);
    assert_eq!(
        state.keyboard_motion.map(|(duration, _)| duration),
        Some(0.25)
    );
    state.set_keyboard_duration(f32::NAN);
    assert_eq!(
        state.keyboard_motion.map(|(duration, _)| duration),
        Some(0.0)
    );
}

#[test]
fn a_sessions_state_is_in_its_rows_words_as_well_as_its_mark() {
    let mut rt = run(scenes::drawer(), COMPACT, false);
    settle(&mut rt);
    let shown = words(&rt);
    assert!(shown.contains("Builder · Waiting for you"), "{shown}");
}
