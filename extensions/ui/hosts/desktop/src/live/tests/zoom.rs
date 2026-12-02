//! The window's zoom: Zoom in and Zoom out step through the page-zoom
//! levels and hold at the first and the last, Actual size goes back to
//! 100%, each change is written to the window file and comes back on a
//! relaunch, and the drawn window is zoomed by Rune.

use systemprompt_device::view::AccountStatus;
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::settings::{DEFAULT_ZOOM, SaveState, ZOOM_STEPS};

use super::super::{Effect, Event, LiveApp, Start, intents, view};
use super::{account, signed_in};

#[expect(
    clippy::needless_pass_by_value,
    reason = "a callback signature takes it by value"
)]
fn zoomed(app: &mut LiveApp, intent: FrameIntent, times: usize) -> u16 {
    for _ in 0..times {
        intents::frame(app, intent.clone());
    }
    app.look().zoom
}

#[test]
fn zoom_in_and_out_step_through_the_levels() {
    let mut app = signed_in();
    assert_eq!(app.look().zoom, 100);
    assert_eq!(zoomed(&mut app, FrameIntent::ZoomIn, 1), 110);
    assert_eq!(zoomed(&mut app, FrameIntent::ZoomIn, 1), 125);
    assert_eq!(zoomed(&mut app, FrameIntent::ZoomOut, 3), 90);
    assert_eq!(zoomed(&mut app, FrameIntent::ZoomOut, 1), 80);
    assert_eq!(zoomed(&mut app, FrameIntent::ZoomOut, 1), 75);
}

#[test]
fn zoom_holds_at_both_ends() {
    let mut app = signed_in();
    let last = ZOOM_STEPS[ZOOM_STEPS.len() - 1];
    assert_eq!(
        zoomed(&mut app, FrameIntent::ZoomIn, ZOOM_STEPS.len() + 2),
        last
    );
    assert_eq!(last, 200);
    app.take_effects();
    intents::frame(&mut app, FrameIntent::ZoomIn);
    assert!(
        app.take_effects().is_empty(),
        "a zoom held at the last level writes nothing"
    );
    assert_eq!(
        zoomed(&mut app, FrameIntent::ZoomOut, ZOOM_STEPS.len() + 2),
        ZOOM_STEPS[0]
    );
    assert_eq!(ZOOM_STEPS[0], 50);
}

#[test]
fn actual_size_goes_back_to_one_hundred_percent() {
    let mut app = signed_in();
    zoomed(&mut app, FrameIntent::ZoomIn, 3);
    assert_ne!(app.look().zoom, DEFAULT_ZOOM);
    assert_eq!(zoomed(&mut app, FrameIntent::ZoomReset, 1), DEFAULT_ZOOM);
}

#[test]
fn a_zoom_is_written_and_comes_back_on_a_relaunch() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::ZoomIn);
    assert_eq!(app.settings.saves.get("zoom"), SaveState::Saving);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::SavePrefs(p)] if p.look.zoom == 110
    ));
    app.on(Event::PrefsSaved(Ok(())));
    assert_eq!(app.settings.saves.get("zoom"), SaveState::Saved);
    let again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        prefs: app.prefs(),
        ..Start::default()
    });
    assert_eq!(again.look().zoom, 110);
}

#[test]
fn a_failed_write_puts_the_zoom_back() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::ZoomIn);
    app.take_effects();
    app.on(Event::PrefsSaved(Err("the disk is full".to_owned())));
    assert_eq!(app.look().zoom, DEFAULT_ZOOM);
    assert!(matches!(
        app.settings.saves.get("zoom"),
        SaveState::Refused { .. }
    ));
}

#[test]
fn the_drawn_window_is_zoomed() {
    let mut app = signed_in();
    zoomed(&mut app, FrameIntent::ZoomIn, 2);
    let rt = capture::start(app, view::view, BRAND_SCHEME[0], (1000.0, 800.0));
    assert!((rt.zoom() - 1.25).abs() < f32::EPSILON, "{}", rt.zoom());
}
