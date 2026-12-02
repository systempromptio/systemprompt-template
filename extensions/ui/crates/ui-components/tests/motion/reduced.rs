use systemprompt_ui_components::environment::{self, Environment};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};

use super::overlays::{ALL, State, close, opener, view};
use crate::{STEP, info, runtime, scheme_tokens, tap, track};

// Why: Rune's reduced-motion fade is 0.15 s; one frame either side covers
// the frame the input lands on and the frame the fade settles on.
const REDUCED_FADE_FRAMES: usize = 11;

#[test]
fn under_reduced_motion_every_overlay_fades_in_place_within_150_ms() {
    for (which, name, surface) in ALL {
        let mut rt = runtime(State { which, open: false }, view);
        rt.set_system_reduced_motion(true);
        tap(&mut rt, opener(which));
        let mut rects = Vec::new();
        let mut settled_at = None;
        for frame in 0..40 {
            rt.frame(STEP);
            if let Some(e) = info(&rt, surface) {
                assert!(
                    (e.scale - 1.0).abs() < 1e-3,
                    "{name} scaled under reduced motion"
                );
                rects.push(e.rect);
                if settled_at.is_none() && e.opacity > 0.999 {
                    settled_at = Some(frame);
                }
            }
        }
        assert!(
            rects
                .windows(2)
                .all(|w| w[0].iter().zip(w[1]).all(|(a, b)| a.total_cmp(&b).is_eq())),
            "{name} travelled: {rects:?}"
        );
        let at = settled_at.unwrap_or_else(|| panic!("{name} never reached full opacity"));
        assert!(at <= REDUCED_FADE_FRAMES, "{name}'s fade took {at} frames");

        close(&mut rt, which);
        let gone = (0..40).position(|_| {
            rt.frame(STEP);
            info(&rt, surface).is_none()
        });
        assert!(
            gone.is_some_and(|f| f <= REDUCED_FADE_FRAMES),
            "{name}'s exit took {gone:?} frames"
        );
    }
}

#[derive(Default)]
struct Shown {
    on: bool,
}

fn shown(s: &Shown, cx: &mut Cx<Shown>) -> El {
    let t = scheme_tokens(cx);
    let mut root = col();
    if s.on {
        root = root.child(motion::overlay(t, text("Held").key("held")));
    }
    root
}

// Why: Rune still fades opacity under reduced motion; the host's setting
// (the environment's `reduced_motion`) makes the kit land an overlay at once
// (N1).
#[test]
fn under_the_hosts_reduced_motion_an_overlay_lands_at_once() {
    environment::set(Environment {
        reduced_motion: true,
        ..Environment::default()
    });
    let mut rt = runtime(Shown::default(), shown);
    rt.update(|s, _| s.on = true);
    let first = track(&mut rt, "held", 1);
    environment::set(Environment {
        reduced_motion: false,
        ..Environment::default()
    });
    let opacity = first.first().copied().flatten().map_or(0.0, |(_, op)| op);
    assert!(opacity > 0.999, "the overlay faded in: {opacity}");
}

#[test]
fn without_reduced_motion_an_overlay_still_fades_in() {
    environment::set(Environment {
        reduced_motion: false,
        ..Environment::default()
    });
    let mut rt = runtime(Shown::default(), shown);
    rt.update(|s, _| s.on = true);
    let first = track(&mut rt, "held", 1);
    let opacity = first.first().copied().flatten().map_or(1.0, |(_, op)| op);
    assert!(opacity < 0.999, "the overlay landed at once: {opacity}");
}
