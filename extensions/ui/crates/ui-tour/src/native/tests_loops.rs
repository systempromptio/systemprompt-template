//! The running indicator (NF-43) and the signature moments (section 4.2)
//! against hand-built frames, with effects on and off.

use super::tests::{capture, d};
use super::{check, loops, signature};
use crate::capture::Capture;

fn running(busy: bool, looping: &[&str], reduced: bool) -> Capture {
    let mut drawn = vec![d("session-header", None, "banner", [0.0, 0.0, 800.0, 32.0])];
    if busy {
        drawn.push(d(
            "session-header/run",
            Some(0),
            "status",
            [700.0, 10.0, 8.0, 8.0],
        ));
    }
    let mut got = capture(drawn);
    // Why: a loading placeholder is busy too, and asks for no loop.
    got.busy.insert("transcript-loading".to_owned());
    got.witness.looping = looping.iter().map(|&l| l.to_owned()).collect();
    got.witness.reduced = reduced;
    got
}

#[test]
fn one_loop_runs_while_busy_and_none_when_idle() {
    assert!(loops::check(&running(true, &["header/run"], false)).is_ok());
    assert!(loops::check(&running(false, &[], false)).is_ok());
    assert!(
        loops::check(&running(true, &[], false)).is_err(),
        "busy and still"
    );
    assert!(
        loops::check(&running(true, &["header/run", "composer/stop"], false)).is_err(),
        "two indicators"
    );
    assert!(
        loops::check(&running(false, &["header/run"], false)).is_err(),
        "idle and moving"
    );
    assert!(check(&running(false, &["header/run"], false)).is_err_and(|e| e.starts_with("N1")));
}

// Why: the ambient wash on the splash and the empty session page is the one
// loop the bar allows with no run (section 4), and only one of it.
#[test]
fn the_ambient_wash_alone_may_loop_with_no_run() {
    assert!(loops::check(&running(false, &["empty/ambient-wash"], false)).is_ok());
    assert!(
        loops::check(&running(
            false,
            &["a/ambient-wash", "b/ambient-wash"],
            false
        ))
        .is_err()
    );
    assert!(loops::check(&running(false, &["empty/ambient-wash"], true)).is_err());
    assert!(loops::check(&running(true, &["header/run", "empty/ambient-wash"], false)).is_err());
}

#[test]
fn nothing_loops_under_reduced_motion() {
    assert!(loops::check(&running(true, &[], true)).is_ok());
    assert!(loops::check(&running(true, &["header/run"], true)).is_err());
}

fn header_with(keys: &[&str], effects: bool) -> Capture {
    let mut drawn = vec![d("session-header", None, "banner", [0.0, 0.0, 800.0, 32.0])];
    for key in keys {
        drawn.push(d(
            &format!("session-header/{key}"),
            Some(0),
            "status",
            [700.0, 10.0, 8.0, 8.0],
        ));
    }
    let mut got = capture(drawn);
    got.witness.effects = effects;
    got
}

#[test]
fn the_header_holds_the_shimmer_or_the_dot_and_never_both() {
    assert!(loops::indicator(&header_with(&["run"], false)).is_ok());
    assert!(loops::indicator(&header_with(&["shimmer"], true)).is_ok());
    assert!(loops::indicator(&header_with(&["run", "shimmer"], true)).is_err());
    assert!(
        loops::indicator(&header_with(&["run"], true)).is_err(),
        "dot with effects"
    );
    assert!(
        loops::indicator(&header_with(&["shimmer"], false)).is_err(),
        "shimmer without"
    );
    let mut reduced = header_with(&["run"], true);
    reduced.witness.reduced = true;
    assert!(
        loops::indicator(&reduced).is_ok(),
        "reduced motion keeps the dot"
    );
}

fn page(under: &str, moment: &str, effects: bool) -> Capture {
    let drawn = vec![
        d("page", None, "generic", [0.0, 0.0, 800.0, 600.0]),
        d(
            &format!("page/{under}"),
            Some(0),
            "generic",
            [0.0, 0.0, 800.0, 600.0],
        ),
        d(
            &format!("page/{under}/{moment}"),
            Some(1),
            "generic",
            [0.0; 4],
        ),
    ];
    let mut got = capture(drawn);
    got.witness.effects = effects;
    got
}

#[test]
fn no_signature_moment_is_drawn_with_effects_off_or_reduced_motion() {
    for moment in ["shimmer", "ambient-wash", "arrival-glow", "drop-glow"] {
        assert!(
            signature::check(&page("empty-session", moment, false)).is_err(),
            "{moment}"
        );
        let mut reduced = page("empty-session", moment, true);
        reduced.witness.reduced = true;
        assert!(signature::check(&reduced).is_err(), "{moment} reduced");
    }
    let mut still = capture(Vec::new());
    still.witness.looping = vec!["splash/ambient-wash".to_owned()];
    assert!(signature::check(&still).is_err(), "a loop with effects off");
    let wash = page("empty-session", "ambient-wash", false);
    assert!(check(&wash).is_err_and(|e| e.starts_with("N1")));
}

#[test]
fn each_moment_is_drawn_only_where_section_4_2_lists_it() {
    assert!(signature::check(&page("empty-session", "ambient-wash", true)).is_ok());
    assert!(signature::check(&page("signin-brand", "ambient-wash", true)).is_ok());
    assert!(signature::check(&page("transcript", "ambient-wash", true)).is_err());
    assert!(signature::check(&page("dock-card", "arrival-glow", true)).is_ok());
    assert!(signature::check(&page("toast", "arrival-glow", true)).is_err());
    assert!(signature::check(&page("composer-footer", "drop-glow", true)).is_ok());
    assert!(signature::check(&page("transcript", "drop-glow", true)).is_err());
    assert!(
        signature::check(&page("transcript", "shimmer", true)).is_err(),
        "idle"
    );
}

#[test]
fn the_wash_stops_and_one_shimmer_runs_while_a_run_is_in_flight() {
    let busy = |moments: &[&str]| {
        let mut got = header_with(&["shimmer"], true);
        for (n, m) in moments.iter().enumerate() {
            let parent = Some(got.drawn.len());
            got.drawn
                .push(d(&format!("empty-session{n}"), None, "generic", [0.0; 4]));
            got.drawn.push(d(
                &format!("empty-session{n}/{m}"),
                parent,
                "generic",
                [0.0; 4],
            ));
        }
        got
    };
    assert!(signature::check(&busy(&[])).is_ok());
    assert!(
        signature::check(&busy(&["ambient-wash"])).is_err(),
        "wash while busy"
    );
    assert!(
        signature::check(&busy(&["shimmer"])).is_err(),
        "two shimmers"
    );
}

#[test]
fn the_arrival_glow_does_not_loop_once_settled() {
    let mut got = page("dock-card", "arrival-glow", true);
    got.witness.looping = vec!["page/dock-card/arrival-glow".to_owned()];
    assert!(signature::check(&got).is_err());
}
