//! The mark's build as data: every piece holds its first pose before its
//! moment, rests after it and moves on the theme's ease-out between; the
//! loop's keys sit where chat-parts.ts puts them; reduced motion is rest;
//! and a drawn mark under reduced motion has nothing looping.

use systemprompt_ui_components::environment::{self, Environment};
use systemprompt_ui_components::mark_build::{
    self, BUILT, CYCLE, MOMENTS, PIECES, Part, Play, Pose, REST, REST_HOLD, TOTAL, frame,
    loop_keys, looped, moment,
};
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, col};
use systemprompt_ui_components::theme::{Embedded, Tokens};
use systemprompt_ui_tour::probe::{scheme_tokens, tokens};

const EPS: f32 = 1e-4;

fn theme() -> &'static Tokens {
    tokens(Embedded::Systemprompt, false)
}

fn same(a: Pose, b: Pose) -> bool {
    [
        (a.rotate, b.rotate),
        (a.scale, b.scale),
        (a.opacity, b.opacity),
        (a.x, b.x),
        (a.clip, b.clip),
    ]
    .iter()
    .all(|(x, y)| (x - y).abs() < EPS)
}

#[test]
fn the_moments_are_the_splash_s() {
    let at = |p: Part| (moment(p).start, moment(p).end);
    assert_eq!(at(Part::Tile), (0.0, 0.83));
    assert_eq!(at(Part::Chevron), (0.52, 1.25));
    assert_eq!(at(Part::Slash), (0.83, 1.56));
    assert_eq!(at(Part::Name), (1.66, 2.4));
    let tile = moment(Part::Tile).from;
    assert!((tile.rotate + 120.0).abs() < EPS && (tile.scale - 0.55).abs() < EPS);
    assert!(tile.opacity.abs() < EPS);
    for p in [Part::Chevron, Part::Slash] {
        let from = moment(p).from;
        assert!((from.rotate + 80.0).abs() < EPS && (from.scale - 0.7).abs() < EPS);
    }
    assert!((moment(Part::Name).from.clip - 1.0).abs() < EPS);
    assert!(moment(Part::Name).from.x < 0.0);
    assert!((BUILT - 1.56).abs() < EPS && (TOTAL - 2.4).abs() < EPS);
    assert!((CYCLE - (BUILT + REST_HOLD)).abs() < EPS && (REST_HOLD - 0.4).abs() < EPS);
}

#[test]
fn a_piece_holds_its_first_pose_before_rests_after_and_eases_between() {
    let t = theme();
    for m in MOMENTS {
        assert!(
            same(frame(t, m.part, m.start - 0.1), m.from),
            "{:?} before",
            m.part
        );
        assert!(
            same(frame(t, m.part, m.end + 0.1), REST),
            "{:?} after",
            m.part
        );
        let mid = m.start + (m.end - m.start) / 2.0;
        let during = frame(t, m.part, mid);
        let share = t.motion.decelerate.eval(0.5);
        let want = (REST.scale - m.from.scale).mul_add(share, m.from.scale);
        assert!((during.scale - want).abs() < EPS, "{:?} mid scale", m.part);
        // Why: an ease-out is past half way at half the time.
        let travelled = (during.clip - m.from.clip).abs() + (during.opacity - m.from.opacity).abs();
        let whole = (REST.clip - m.from.clip).abs() + (REST.opacity - m.from.opacity).abs();
        assert!(travelled >= whole / 2.0, "{:?} eases out", m.part);
    }
}

#[test]
fn the_loop_keys_sit_at_the_moments_share_of_the_cycle() {
    for part in PIECES {
        let m = moment(part);
        let keys = loop_keys(part);
        let ats: Vec<f32> = keys.iter().map(|k| k.at).collect();
        assert!((ats[0]).abs() < EPS && (ats[3] - 1.0).abs() < EPS);
        assert!((ats[1] - m.start / CYCLE).abs() < EPS);
        assert!((ats[2] - m.end / CYCLE).abs() < EPS);
        assert!(same(keys[0].pose, m.from) && same(keys[1].pose, m.from));
        assert!(same(keys[2].pose, REST) && same(keys[3].pose, REST));
        assert!(keys[2].eased && !keys[1].eased);
    }
}

#[test]
fn the_working_mark_loops_the_build_and_rests_under_reduced_motion() {
    let t = theme();
    for part in PIECES {
        let m = moment(part);
        let probe = m.start + (m.end - m.start) / 3.0;
        assert!(same(
            looped(t, part, probe, false),
            looped(t, part, probe + CYCLE, false)
        ));
        assert!(same(looped(t, part, BUILT + REST_HOLD / 2.0, false), REST));
        for s in [0.0, probe, BUILT, CYCLE * 3.5] {
            assert!(same(looped(t, part, s, true), REST), "{part:?} at {s}");
        }
    }
}

fn drawn(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col().child(mark_build::mark(t, "m", t.icons.md, Play::Loop))
}

#[test]
fn under_reduced_motion_the_drawn_mark_holds_still_at_rest() {
    environment::set(Environment {
        reduced_motion: true,
        ..Environment::default()
    });
    let mut rt = Runtime::new((), drawn, (200.0, 200.0), Env::new(false, 2.0));
    rt.frame(0.0);
    rt.frame(0.5);
    for part in PIECES {
        let key = mark_build::piece_key("m", part);
        let e = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key.as_str()))
            .unwrap_or_else(|| panic!("{key} not drawn"));
        assert!(e.loop_phase.is_none(), "{key} loops");
        assert!((e.opacity - 1.0).abs() < 1e-3 && (e.scale - 1.0).abs() < 1e-3);
    }
    environment::set(Environment::default());
}

#[test]
fn while_motion_is_on_every_piece_loops() {
    environment::set(Environment::default());
    let mut rt = Runtime::new((), drawn, (200.0, 200.0), Env::new(false, 2.0));
    rt.frame(0.0);
    rt.frame(0.5);
    for part in PIECES {
        let key = mark_build::piece_key("m", part);
        assert!(
            rt.elements()
                .into_iter()
                .any(|e| e.key.as_deref() == Some(key.as_str()) && e.loop_phase.is_some()),
            "{key} does not loop"
        );
    }
}
