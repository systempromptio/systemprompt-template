//! The pane toggle pressed in the real view at the walk's window (1200 by
//! 800 points): on an empty session and on Home the press opens the pane
//! and its column is drawn beside the conversation, not only flagged open
//! in the state.

use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::frame::FrameIntent;

use super::super::{LiveApp, intents, view};
use super::signed_in;

const WINDOW: (f32, f32) = (1200.0, 800.0);

fn settle(rt: &mut Runtime<LiveApp>) {
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
}

fn drawn(rt: &Runtime<LiveApp>, key: &str) -> Option<[f32; 4]> {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .map(|e| e.rect)
}

fn open(rt: &mut Runtime<LiveApp>) -> bool {
    let mut open = false;
    rt.update(|app, _| open = app.work.side.open);
    open
}

fn pressed_open(intent: FrameIntent) -> Runtime<LiveApp> {
    let mut app = signed_in();
    intents::frame(&mut app, intent);
    app.take_effects();
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], WINDOW);
    settle(&mut rt);
    assert!(!open(&mut rt), "the pane starts closed");
    assert!(
        drawn(&rt, "column-pane").is_none(),
        "a closed pane draws no column"
    );
    Run::tap(&mut rt, "toggle-pane");
    settle(&mut rt);
    rt
}

fn assert_column(rt: &mut Runtime<LiveApp>) {
    assert!(open(rt), "the press opens the pane");
    let column = drawn(rt, "column-pane").unwrap_or_else(|| panic!("no pane column drawn"));
    assert!(column[2] > 0.0, "the column has width: {column:?}");
    assert!(
        column[0] + column[2] <= WINDOW.0 + 0.5,
        "the column is inside the window: {column:?}"
    );
    let pane = drawn(rt, "work-pane").unwrap_or_else(|| panic!("no work-pane drawn"));
    assert!(pane[2] > 0.0, "the pane is drawn in its column: {pane:?}");
}

#[test]
fn the_pane_toggle_draws_the_pane_column_on_an_empty_session() {
    let mut rt = pressed_open(FrameIntent::NewSession);
    assert_column(&mut rt);
    Run::tap(&mut rt, "toggle-pane");
    settle(&mut rt);
    assert!(!open(&mut rt), "a second press closes it");
    assert!(drawn(&rt, "column-pane").is_none());
}

#[test]
fn the_pane_toggle_draws_the_pane_column_beside_home() {
    let mut rt = pressed_open(FrameIntent::OpenHome);
    assert_column(&mut rt);
}

// Why: the walk's 90-chrome opens the project switcher, closes it with
// Escape and then presses the pane toggle; that press must still open it.
#[test]
fn the_pane_toggle_opens_the_pane_after_a_picker_closed_with_escape() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::NewSession);
    app.take_effects();
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], WINDOW);
    settle(&mut rt);
    Run::tap(&mut rt, "project-switcher");
    settle(&mut rt);
    assert!(drawn(&rt, "picker-panel").is_some(), "the switcher opens");
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    settle(&mut rt);
    assert!(drawn(&rt, "picker-panel").is_none(), "Escape closes it");
    Run::tap(&mut rt, "toggle-pane");
    settle(&mut rt);
    assert_column(&mut rt);
}
