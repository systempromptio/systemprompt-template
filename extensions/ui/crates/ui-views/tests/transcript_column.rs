// The transcript's text column (DynWork's conversation.css): the frame caps
// the conversation at the person's timeline measure and centres it, so a wide
// window never runs a line edge to edge, the rows and the composer share both
// edges, and a phone's rows fill the width they are given.

use systemprompt_ui_views::components::size_class::SizeClass;
use systemprompt_ui_views::frame::TimelineWidth;

use crate::conv::{BRAND, PHONE, SessionHost, WIDE, find, run_at};

const EPS: f32 = 0.5;

fn at(window: (f32, f32)) -> SessionHost {
    let mut host = SessionHost::new(BRAND, false);
    host.size = SizeClass::from_width(window.0);
    host.width = window.0;
    host
}

#[test]
fn a_wide_window_caps_the_rows_at_the_timeline_measure() {
    let rt = run_at(at(WIDE), WIDE);
    let rows = find(&rt, "transcript-rows").rect;
    let cap = TimelineWidth::default().column();
    assert!((rows[2] - cap).abs() < EPS, "rows {rows:?}, cap {cap}");
    assert!(
        rows[2] < WIDE.0,
        "a wide window does not run the rows edge to edge"
    );
}

#[test]
fn the_measures_widen_from_focused_to_wide() {
    assert!(TimelineWidth::Focused.column() < TimelineWidth::Comfortable.column());
    assert!(TimelineWidth::Comfortable.column() < TimelineWidth::Wide.column());
}

#[test]
fn a_phone_s_rows_fill_the_column() {
    let rt = run_at(at(PHONE), PHONE);
    let rows = find(&rt, "transcript-rows").rect;
    let view = find(&rt, "transcript").rect;
    assert!((rows[2] - view[2]).abs() < EPS, "{rows:?} in {view:?}");
}
