// Stillness is structural (native bar N1): what a state change mounts is
// at full opacity on the very next frame, with no entrance fade. Each
// change here is caused by input, the only kind Rune would animate.

use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Runtime};
use systemprompt_ui_views::frame::Destination;

use crate::common::{BRAND, DESKTOP, Host, Run, frame_view, run};

fn shown(rt: &Runtime<Host>, pick: impl Fn(&ElementInfo) -> bool) -> Vec<ElementInfo> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && pick(e))
        .collect()
}

fn assert_landed(rt: &Runtime<Host>, what: &str, pick: impl Fn(&ElementInfo) -> bool) {
    let mounted = shown(rt, pick);
    assert!(!mounted.is_empty(), "{what} did not mount");
    for e in mounted {
        assert!(
            e.opacity > 0.999 && !e.moving,
            "{what}: {:?} is fading in (opacity {})",
            e.key,
            e.opacity
        );
    }
}

#[test]
fn a_new_sidebar_row_lands_at_once() {
    let mut rt = run(Host::new(BRAND, false), frame_view, DESKTOP);
    let before = shown(&rt, |e| e.role == "option").len();
    Run::tap(&mut rt, "expander");
    rt.frame(1.0 / 60.0);
    assert!(
        shown(&rt, |e| e.role == "option").len() > before,
        "no child row"
    );
    assert_landed(&rt, "session rows", |e| e.role == "option");
}

#[test]
fn a_new_destination_lands_at_once() {
    let mut host = Host::new(BRAND, false);
    host.arrives_on_open = Some(Destination {
        id: "inbox".to_owned(),
        label: "Inbox".to_owned(),
        icon: &kit_glyphs::INBOX,
        count: None,
        selected: false,
        unavailable: None,
    });
    let mut rt = run(host, frame_view, DESKTOP);
    Run::tap(&mut rt, "destination-settings");
    rt.frame(1.0 / 60.0);
    assert_landed(&rt, "the new destination", |e| {
        e.path.contains("destination-inbox")
    });
}

// Opens session `i` of the fixture (session 1 is running, the rest idle).
fn open_session(i: usize) -> Runtime<Host> {
    let host = Host::new(BRAND, false);
    let key = format!("session-{}", host.ids[i].as_str());
    let mut rt = run(host, frame_view, DESKTOP);
    Run::tap(&mut rt, &key);
    rt.frame(1.0 / 60.0);
    rt
}

fn looping(rt: &Runtime<Host>) -> Vec<ElementInfo> {
    shown(rt, |e| e.loop_phase.is_some())
}

// Everything in the header lands at once except the run indicator, whose
// loop is the one motion a running session is allowed (section 4).
#[test]
fn the_session_header_lands_at_once() {
    let rt = open_session(1);
    assert_landed(&rt, "the session header", |e| {
        e.path.contains("session-header") && e.loop_phase.is_none()
    });
}

#[test]
fn exactly_one_element_loops_while_a_run_is_busy() {
    let mut rt = open_session(1);
    rt.frame(0.25);
    let loops = looping(&rt);
    let keys: Vec<_> = loops.iter().map(|e| e.path.clone()).collect();
    assert_eq!(loops.len(), 1, "one running indicator, found {keys:?}");
    let dot = &loops[0];
    assert!(
        dot.path.contains("session-header") && dot.key.as_deref() == Some("run"),
        "the loop is the header's run dot, not {keys:?}"
    );
    assert!(dot.moving, "the run dot visibly runs");
}

#[test]
fn nothing_loops_while_the_session_is_idle() {
    let mut rt = open_session(0);
    rt.frame(0.25);
    let keys: Vec<_> = looping(&rt).into_iter().map(|e| e.path).collect();
    assert!(keys.is_empty(), "looping while idle: {keys:?}");
}

#[test]
fn the_run_indicator_is_still_under_reduced_motion() {
    let mut rt = open_session(1);
    rt.set_system_reduced_motion(true);
    rt.frame(1.0 / 60.0);
    rt.frame(0.25);
    let moving: Vec<_> = shown(&rt, |e| e.loop_phase.is_some() && e.moving)
        .into_iter()
        .map(|e| e.path)
        .collect();
    assert!(moving.is_empty(), "moving under reduced motion: {moving:?}");
}
