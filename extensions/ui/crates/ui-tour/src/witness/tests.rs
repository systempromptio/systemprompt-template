//! The watch on hand-built frames: loops, staggers and timed changes.

use super::timing::{
    Timed, Way, drawer_spring, off_token, on_spring, on_token, spring_frames, tokens,
};
use super::*;

fn seen(path: &str, opacity: f32, looping: bool) -> Seen {
    Seen {
        path: format!("row/{path}"),
        key: None,
        parent: "row".to_owned(),
        opacity,
        looping,
        phase: None,
        exiting: false,
        bound: false,
    }
}

fn phased(path: &str, phase: Option<f64>) -> Seen {
    Seen {
        phase,
        ..seen(path, 1.0, phase.is_some())
    }
}

fn loops(frames: &[Vec<Seen>]) -> Vec<String> {
    let mut w = Watch::default();
    for frame in frames {
        record(&mut w, frame);
    }
    looping(&w)
}

#[test]
fn a_phase_that_moves_on_the_last_frame_is_a_running_loop() {
    let frames: Vec<Vec<Seen>> = (0..10u8)
        .map(|i| {
            vec![
                phased("title", None),
                phased("dot", Some(f64::from(i) / 10.0)),
            ]
        })
        .collect();
    assert_eq!(loops(&frames), vec!["row/dot".to_owned()]);
}

#[test]
fn a_loop_at_rest_or_gone_is_not_running() {
    let rest: Vec<Vec<Seen>> = (0..10).map(|_| vec![phased("dot", Some(1.0))]).collect();
    assert_eq!(loops(&rest).len(), 0);
    let mut ended: Vec<Vec<Seen>> = (0..5u8)
        .map(|i| vec![phased("dot", Some(f64::from(i) / 10.0))])
        .collect();
    ended.extend((0..5).map(|_| vec![phased("title", None)]));
    assert_eq!(loops(&ended).len(), 0);
}

fn run(frames: &[Vec<Seen>]) -> Vec<String> {
    let mut w = Watch::default();
    for frame in frames {
        record(&mut w, frame);
    }
    staggered(&w)
}

#[test]
fn siblings_that_finish_entering_apart_past_the_bound_are_a_stagger() {
    let frames: Vec<Vec<Seen>> = (0..20u8)
        .map(|i| {
            vec![
                seen("title", 1.0, false),
                seen("meta", f32::from(i) / 19.0, false),
            ]
        })
        .collect();
    assert_eq!(run(&frames).len(), 1);
}

#[test]
fn a_stagger_within_fluents_bound_is_admitted_and_one_past_it_is_not() {
    let w = |frames: u8| {
        let mut w = Watch::default();
        for i in 0..=frames {
            record(
                &mut w,
                &[
                    seen("first", 1.0, false),
                    seen("last", f32::from(i) / f32::from(frames), false),
                ],
            );
        }
        w
    };
    let near = w(8);
    assert_eq!(staggered(&near).len(), 0);
    assert_eq!(staggers(&near).len(), 1);
    let far = w(20);
    assert_eq!(staggered(&far).len(), 1);
    assert_eq!(staggers(&far).len(), 0);
}

fn fade(frames: u8) -> Watch {
    let mut w = Watch::default();
    record(&mut w, &[seen("panel", 0.0, false)]);
    for i in 1..=frames {
        record(
            &mut w,
            &[seen("panel", f32::from(i) / f32::from(frames), false)],
        );
    }
    record(&mut w, &[seen("panel", 1.0, false)]);
    w
}

#[test]
fn an_entrance_on_a_motion_token_is_timed_and_one_between_them_is_not() {
    let t = tokens();
    // Why: a fade over 10 frames is 167 ms (`normal`); 13 is 217 ms,
    // between two tokens.
    let normal = fade(10).fades.timed(&BTreeSet::new());
    assert_eq!(normal.len(), 1);
    assert_eq!(normal[0].way, Way::Enter);
    assert!(on_token(normal[0].frames, &t));
    let between = fade(13).fades.timed(&BTreeSet::new());
    assert!(!on_token(between[0].frames, &t));
    let long = fade(40).fades.timed(&BTreeSet::new());
    assert!(!on_token(long[0].frames, &t), "past emphasis");
}

#[test]
fn an_exit_is_timed_from_its_leaving_frames() {
    let mut w = Watch::default();
    record(&mut w, &[seen("menu", 1.0, false)]);
    for _ in 0..5 {
        let mut leaving = seen("menu", 0.5, false);
        leaving.exiting = true;
        record(&mut w, &[leaving]);
    }
    let timed = w.fades.timed(&BTreeSet::new());
    let exit = timed.iter().find(|t| t.way == Way::Exit).map(|t| t.frames);
    assert_eq!(exit, Some(5));
    assert!(on_token(5, &tokens()), "83 ms is `fast`");
}

#[test]
fn a_still_mount_and_a_loop_are_not_timed() {
    let mut w = Watch::default();
    for _ in 0..5 {
        record(&mut w, &[seen("title", 1.0, false)]);
    }
    assert_eq!(w.fades.timed(&BTreeSet::new()).len(), 0);
    let mut looped = BTreeSet::new();
    looped.insert("row/panel".to_owned());
    assert_eq!(fade(13).fades.timed(&looped).len(), 0);
}

#[test]
fn a_pulse_beside_still_siblings_is_not_a_stagger() {
    let frames: Vec<Vec<Seen>> = (0..60u8)
        .map(|i| {
            let pulse = 0.6f32.mul_add(f32::from(i) / 59.0, 0.4);
            vec![seen("title", 1.0, false), seen("running", pulse, true)]
        })
        .collect();
    assert_eq!(run(&frames).len(), 0);
}

#[test]
fn a_path_that_once_looped_stays_out_when_its_mark_changes() {
    let mut frames: Vec<Vec<Seen>> = (0..5)
        .map(|_| vec![seen("subject", 1.0, false), seen("state", 0.4, true)])
        .collect();
    frames.extend((0..5).map(|_| vec![seen("subject", 1.0, false), seen("state", 1.0, false)]));
    assert_eq!(run(&frames).len(), 0);
}

#[test]
fn a_remount_is_judged_with_what_mounted_beside_it() {
    let mut frames = vec![
        vec![seen("page", 1.0, false), seen("panel", 0.2, false)],
        vec![seen("page", 1.0, false)],
    ];
    frames.extend((0..5).map(|_| vec![seen("page", 1.0, false), seen("panel", 1.0, false)]));
    assert_eq!(run(&frames).len(), 0);
}

// Why: the gate's chosen instance flies as a session's title does; any
// other matched flight is one N1 forbids.
#[test]
fn a_flight_onto_a_session_or_an_instance_is_connected() {
    assert!(lands_connected("session:header:s1"));
    assert!(lands_connected("instance:head:example.com"));
    assert!(!lands_connected("signin-heading"));
}

// Why: a close shown when the pointer or focus reaches its row, 90 frames
// after the row mounted, as the open-session row draws it.
fn reveal(bound: bool, close: f32) -> Vec<Seen> {
    vec![
        seen("title", 1.0, false),
        Seen {
            bound,
            ..seen("close", close, false)
        },
    ]
}

#[test]
fn a_control_revealed_by_hover_or_focus_is_not_a_stagger() {
    let mut frames: Vec<Vec<Seen>> = (0..90).map(|_| reveal(false, 0.0)).collect();
    frames.push(reveal(true, 1.0));
    assert_eq!(run(&frames), Vec::<String>::new());
}

#[test]
fn a_late_entrance_with_no_hover_or_focus_on_it_is_still_a_stagger() {
    let mut frames: Vec<Vec<Seen>> = (0..90).map(|_| reveal(false, 0.0)).collect();
    frames.push(reveal(false, 1.0));
    assert_eq!(run(&frames).len(), 1);
    let fading: Vec<Vec<Seen>> = (0..=40u8)
        .map(|i| reveal(false, f32::from(i) / 40.0))
        .collect();
    assert_eq!(
        run(&fading).len(),
        1,
        "a slow staggered fade past the bound"
    );
}

#[test]
fn a_drawer_on_its_spring_passes_and_on_an_arbitrary_duration_fails() {
    let spring = drawer_spring();
    let settle = spring_frames(spring);
    assert!(on_spring(settle, Way::Enter, spring));
    assert!(
        on_spring(settle * 3, Way::Enter, spring),
        "a drag holds the panel longer"
    );
    assert!(!on_spring(settle / 2, Way::Enter, spring));
    assert!(
        on_spring(settle / 2, Way::Exit, spring),
        "closed part way open"
    );
    assert!(!on_spring(settle * 3, Way::Exit, spring));
    let mut on_drawer = BTreeSet::new();
    on_drawer.insert("row/nav-drawer".to_owned());
    let timed = |frames| Timed {
        path: "row/nav-drawer".to_owned(),
        way: Way::Enter,
        frames,
    };
    let t = tokens();
    assert_eq!(
        off_token(&[timed(settle)], &t, &on_drawer, spring),
        Vec::<String>::new()
    );
    assert_eq!(off_token(&[timed(9)], &t, &on_drawer, spring).len(), 1);
    assert_eq!(
        off_token(&[timed(settle)], &t, &BTreeSet::new(), spring).len(),
        1,
        "an element not keyed as a drawer is held to the fade tokens"
    );
}

#[test]
fn only_a_drag_held_drawer_arrival_is_left_out_under_reduced_motion() {
    let spring = drawer_spring();
    let settle = spring_frames(spring);
    let mut on_drawer = BTreeSet::new();
    on_drawer.insert("row/nav-drawer".to_owned());
    let at = |frames, way| Timed {
        path: "row/nav-drawer".to_owned(),
        way,
        frames,
    };
    assert!(timing::held(
        &at(settle * 3, Way::Enter),
        &on_drawer,
        spring
    ));
    assert!(!timing::held(&at(settle, Way::Enter), &on_drawer, spring));
    assert!(!timing::held(
        &at(settle * 3, Way::Exit),
        &on_drawer,
        spring
    ));
    assert!(!timing::held(
        &at(settle * 3, Way::Enter),
        &BTreeSet::new(),
        spring
    ));
}
