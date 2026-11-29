// Every state change in the frame runs through Rune's motion gate on the
// virtual clock, and selecting a session flies its title to the header.

use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
use systemprompt_ui_views::frame::{SHARED_MATCH_PREFIX, shared_title};

use crate::common::{
    BRAND, DESKTOP, FAILED, Host, Run, View, at, find, frame_view, has, header_view, matrix,
    titlebar_view, width,
};

const HZ: f64 = 120.0;
// Why: long enough for the slowest motion token any brand declares to land,
// so a check of the last half second sees the frame at rest.
const SETTLE: f64 = 2.0;

fn start(host: Host, view: View) -> Run<Host> {
    let dark = host.dark;
    let mut r = Run::new(Runtime::new(host, view, DESKTOP, Env::new(dark, 1.0)), HZ);
    r.idle(1.0);
    r.step();
    r
}

fn collapse(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(Host::new(brand, dark), frame_view);
    r.act("tap toggle", |rt| Run::tap(rt, "toggle-sidebar"));
    r.play(SETTLE);
    r.rec
}

fn select(brand: Embedded, dark: bool) -> Recording {
    let host = Host::new(brand, dark);
    let key = format!("session-{}", host.ids[0].as_str());
    let mut r = start(host, frame_view);
    r.act("tap row", |rt| Run::tap(rt, &key));
    r.play(SETTLE);
    r.rec
}

fn sync_fails(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(Host::new(brand, dark), titlebar_view);
    r.act("sync fails", |rt| {
        rt.update(|host, tx| {
            tx.animated();
            host.sync = FAILED;
        });
    });
    r.play(SETTLE);
    r.rec
}

fn header_loads(brand: Embedded, dark: bool) -> Recording {
    let mut host = Host::new(brand, dark);
    host.selected = Some(0);
    let mut r = start(host, header_view);
    r.act("session read", |rt| {
        rt.update(|host, tx| {
            tx.animated();
            host.header = Some(host.ready(0));
        });
    });
    r.play(SETTLE);
    r.rec
}

fn cell(
    name: &str,
    brand: Embedded,
    dark: bool,
    record: fn(Embedded, bool) -> Recording,
) -> (String, Job) {
    let scheme = if dark { "dark" } else { "light" };
    (
        format!("{name}/{}/{scheme}", brand.id()),
        Box::new(move || record(brand, dark)),
    )
}

// Why: both brands' disclosure and morph springs are timed for short
// travel. Over the sidebar's full width a spring starting from rest steps
// faster than the jerk rule allows on its second frame, and graphite's 0.11 s
// morph carries the title past the hand-off tolerance within the first
// recorded frame. The springs are theme tokens; tuning them for travel is
// the theme's (reported in the lane's hand-off).
const ALLOW: &[AllowRow] = &[
    AllowRow::new(
        "jerk",
        "body/sidebar",
        "sidebar-collapse",
        "a disclosure spring from rest over the sidebar's width",
    )
    .max(4),
    AllowRow::new(
        "bad-handover",
        "title-slot/title",
        "row-select/graphite",
        "graphite's morph spring outruns the first frame",
    )
    .max(2),
    AllowRow::new(
        "pop-out",
        "title-slot/title",
        "row-select/graphite",
        "follows the hand-off above",
    )
    .max(2),
];

#[test]
fn frame_motion_gate() {
    let mut cells = Vec::new();
    for (brand, dark) in matrix() {
        cells.push(cell("sidebar-collapse", brand, dark, collapse));
        cells.push(cell("row-select", brand, dark, select));
        cells.push(cell("sync-change", brand, dark, sync_fails));
        cells.push(cell("header-ready", brand, dark, header_loads));
    }
    motion_gate::gate_rows(cells, ALLOW);
}

#[test]
fn selecting_a_session_flies_its_title_to_the_header() {
    let host = Host::new(BRAND, false);
    let key = format!("session-{}", host.ids[0].as_str());
    let id = shared_title(&host.ids[0]);
    assert!(id.starts_with(SHARED_MATCH_PREFIX));
    let mut rt = Runtime::new(host, frame_view, DESKTOP, Env::new(false, 1.0));
    rt.frame(0.0);
    let row_title = at(&rt, &format!("{key}/title-slot/title"));
    Run::tap(&mut rt, &key);
    rt.frame(1.0 / HZ);
    let flights = rt.matched_handovers();
    assert_eq!(flights.len(), 1, "one shared-element flight: {flights:?}");
    let flight = &flights[0];
    assert_eq!(
        flight.from, row_title.path,
        "the flight leaves from the row's title"
    );
    assert!(
        flight.to.contains("session-header"),
        "the flight lands on the header: {}",
        flight.to
    );
    assert!(has(&rt, "title-open"));
}

#[test]
fn reduced_motion_lands_the_collapse_and_flies_nothing() {
    let host = Host::new(BRAND, true);
    let key = format!("session-{}", host.ids[0].as_str());
    let mut rt = Runtime::new(host, frame_view, DESKTOP, Env::new(true, 1.0));
    rt.set_system_reduced_motion(true);
    rt.frame(0.0);
    Run::tap(&mut rt, &key);
    rt.frame(1.0 / HZ);
    assert!(rt.matched_handovers().is_empty());
    Run::tap(&mut rt, "toggle-sidebar");
    rt.frame(1.0 / HZ);
    assert!(
        width(&find(&rt, "sidebar")) < 0.5,
        "under reduced motion the sidebar closes at once"
    );
    rt.update(|host, _| assert!(matches!(host.header, Some(HeaderState::Ready(_)))));
}
