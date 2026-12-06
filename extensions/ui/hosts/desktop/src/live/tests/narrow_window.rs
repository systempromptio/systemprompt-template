//! The real window under the compact breakpoint (`DynWork`'s narrow.css): the
//! working pane rises as a bottom sheet the theme's share of the height tall
//! on the window's bottom edge and the sidebar opens as a layer over the
//! chat; at a desktop width the pane stays a column beside the chat and no
//! sheet is drawn.

use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_tour::probe::{find, has};
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::frame::work::WorkIntent;
use systemprompt_ui_views::frame::{DETAILS_SHEET, FrameIntent};

use super::super::{LiveApp, intents, view};
use super::work_pane::open_session;

const NARROW: (f32, f32) = (390.0, 800.0);
const DESK: (f32, f32) = (1280.0, 800.0);

fn drawn(app: LiveApp, window: (f32, f32)) -> Runtime<LiveApp> {
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], window);
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    rt
}

fn with_pane() -> LiveApp {
    let mut app = open_session();
    intents::frame(&mut app, FrameIntent::Work(WorkIntent::TogglePane));
    app.take_effects();
    assert!(app.work.side.open);
    app
}

#[test]
fn a_narrow_window_draws_the_pane_as_a_bottom_sheet() {
    let t = current().tokens(false);
    let rt = drawn(with_pane(), NARROW);
    let frame = find(&rt, "frame").rect;
    let sheet = find(&rt, DETAILS_SHEET).rect;
    assert!(
        frame[3].mul_add(-t.layout.sheet_share, sheet[3]).abs() < 1.0,
        "the theme's share: {sheet:?} in {frame:?}"
    );
    assert!(
        ((sheet[1] + sheet[3]) - (frame[1] + frame[3])).abs() < 1.0,
        "on the bottom edge: {sheet:?}"
    );
    assert!(sheet[1] > frame[1], "a strip of the chat stays above it");
    assert!(has(&rt, "pane-page"), "the pane's page is in the sheet");
}

#[test]
fn a_desktop_window_keeps_the_pane_beside_the_chat() {
    let rt = drawn(with_pane(), DESK);
    assert!(!has(&rt, DETAILS_SHEET));
    assert!(!has(&rt, "pane-page"));
}

#[test]
fn a_narrow_window_opens_the_sidebar_as_a_layer_over_the_chat() {
    let mut app = open_session();
    app.drawer.open();
    let rt = drawn(app, NARROW);
    let panel = find(&rt, "nav-drawer").rect;
    let main = find(&rt, "main").rect;
    assert!(
        panel[0] <= main[0] + 1.0,
        "from the leading edge: {panel:?}"
    );
    assert!(has(&rt, "main"), "the chat stays under it");
    let rt = drawn(open_session(), DESK);
    assert!(!has(&rt, "nav-drawer"), "a desktop's sidebar is a column");
}
