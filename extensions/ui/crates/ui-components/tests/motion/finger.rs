use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::motion::{self, Flick};
use systemprompt_ui_components::theme::{Embedded, UiTheme};

const LOOKAHEAD: f32 = 0.15;

// Why: Rune hands a drag no velocity, so a flick's speed comes from its
// last two clocked samples; samples in one frame share a clock.
#[test]
fn a_flick_reads_its_speed_from_the_last_two_clocked_samples() {
    let mut f = Flick::default();
    assert!(f.velocity().abs() < f32::EPSILON);
    f.sample(1.0, 0.1);
    f.sample(1.0, 0.2);
    assert!(
        f.velocity().abs() < f32::EPSILON,
        "one clock is no speed yet"
    );
    f.sample(1.1, 0.3);
    assert!((f.velocity() - 1.0).abs() < 1e-3, "{}", f.velocity());
    assert_eq!(f.completes(LOOKAHEAD), (0.3 + LOOKAHEAD > 0.5));
    f.sample(1.11, 0.3);
    assert!(
        (f.velocity() - 1.0).abs() < 1e-3,
        "the lift keeps the speed"
    );
    f.sample(1.5, 0.3);
    assert!(
        f.velocity().abs() < 1e-3,
        "a finger that rested has stopped"
    );
}

#[test]
fn a_fast_flick_completes_early_and_a_slow_drag_needs_halfway() {
    let mut fast = Flick::default();
    fast.sample(0.0, 0.2);
    fast.sample(0.016, 0.32);
    assert!(
        fast.completes(LOOKAHEAD),
        "a flick past 30 percent completes"
    );
    let mut slow = Flick::default();
    slow.sample(0.0, 0.44);
    slow.sample(0.05, 0.45);
    assert!(
        !slow.completes(LOOKAHEAD),
        "a slow drag under halfway cancels"
    );
    let mut back = Flick::default();
    back.sample(0.0, 0.7);
    back.sample(0.016, 0.62);
    assert!(
        !back.completes(LOOKAHEAD),
        "a flick back cancels past halfway"
    );
}

#[test]
fn a_clocked_drawer_release_reads_velocity_and_reports_a_change() {
    let mut d = DrawerState::default();
    d.drag_to_at(0.2, 0.0);
    d.drag_to_at(0.35, 0.016);
    assert!(d.release_after(LOOKAHEAD), "a quick drag opens it");
    assert!(d.is_open());
    d.drag_to_at(0.95, 0.0);
    d.drag_to_at(0.94, 0.5);
    assert!(!d.release_after(LOOKAHEAD), "a slow nudge leaves it open");
    assert!(d.is_open());
}

#[test]
fn the_dim_follows_the_falloff() {
    let t = UiTheme::embedded(Embedded::Systemprompt).tokens(true);
    for p in [0.0f32, 0.25, 0.5, 1.0] {
        let want = p.powf(t.motion.dim_falloff);
        assert!((motion::dim_level(t, p) - want).abs() < 1e-6);
    }
    assert!(
        motion::dim_level(t, 0.5) < 0.5,
        "early in a drag the dim is lighter"
    );
    assert!((motion::nav_offset(0.25, 400.0) - 300.0).abs() < 1e-3);
    assert!(
        t.motion
            .drift
            .mul_add(400.0, motion::drift_offset(t, 1.0, 400.0))
            .abs()
            < 1e-3
    );
}
