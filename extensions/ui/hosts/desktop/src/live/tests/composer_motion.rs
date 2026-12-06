//! The composer's send motion reaches the window: a send's lift and an
//! empty Enter's shake stamped on the composer move on the poll's clock,
//! end on the emphasis length (the normal one under reduced motion) and
//! stop asking for frames once they have ended.

use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::composer::{SendMotion, SendMotionKind, motion_frame};
use systemprompt_ui_views::settings::MotionPref;

use super::super::LiveApp;
use super::super::motion::step_send;
use super::signed_in;

fn spans() -> (f64, f64) {
    let m = &current().tokens(false).motion;
    (f64::from(m.emphasis), f64::from(m.normal))
}

fn stamped(kind: SendMotionKind) -> LiveApp {
    let mut app = signed_in();
    app.composer.stamp(kind, 1.0);
    app
}

#[test]
fn a_send_starts_the_lift_and_the_poll_moves_it() {
    let (emphasis, _) = spans();
    let mut app = stamped(SendMotionKind::Launch);
    assert!(step_send(&mut app, 1.0 + emphasis / 2.0));
    let t = current().tokens(false);
    assert!(motion_frame(t, &app.composer, false).moves());
}

#[test]
fn an_empty_enter_starts_the_shake() {
    let (emphasis, _) = spans();
    let mut app = stamped(SendMotionKind::Shake);
    assert!(step_send(&mut app, 1.0 + emphasis / 3.0));
    assert!(matches!(
        app.composer.motion,
        Some(SendMotion {
            kind: SendMotionKind::Shake,
            ..
        })
    ));
}

#[test]
fn the_poll_ends_the_motion_and_stops_asking() {
    let (emphasis, _) = spans();
    let mut app = stamped(SendMotionKind::Launch);
    assert!(!step_send(&mut app, 1.0 + emphasis));
    assert!(app.composer.motion.is_none());
    assert!(!step_send(&mut app, 2.0 + emphasis));
}

#[test]
fn reduced_motion_moves_nothing_and_ends_sooner() {
    let (_, normal) = spans();
    let mut app = stamped(SendMotionKind::Shake);
    app.settings.look.reduce_motion = MotionPref::On;
    assert!(step_send(&mut app, 1.0 + normal / 2.0));
    let t = current().tokens(false);
    assert!(!motion_frame(t, &app.composer, true).moves());
    assert!(!step_send(&mut app, 1.0 + normal));
}

#[test]
fn nothing_stamped_asks_for_no_frame() {
    let mut app = signed_in();
    assert!(!step_send(&mut app, 5.0));
}
