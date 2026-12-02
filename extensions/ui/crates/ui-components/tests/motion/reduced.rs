use super::overlays::{ALL, State, close, opener, view};
use crate::{STEP, info, runtime, tap};

// Why: Rune's reduced-motion fade is 0.15 s; one frame either side covers
// the frame the input lands on and the frame the fade settles on.
const REDUCED_FADE_FRAMES: usize = 11;

#[test]
#[expect(clippy::float_cmp, reason = "exact equality is what the test asserts")]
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
            rects.windows(2).all(|w| w[0] == w[1]),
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
