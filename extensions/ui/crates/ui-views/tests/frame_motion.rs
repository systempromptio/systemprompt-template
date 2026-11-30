// Every state change in the frame runs through Rune's motion gate on the
// virtual clock, and selecting a session flies its title to the header.

use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime, TouchPhase};
use systemprompt_ui_views::frame::{FrameIntent, SHARED_MATCH_PREFIX, SizeClass, shared_title};

use crate::common::{
    BRAND, DESKTOP, FAILED, Host, PHONE, Run, View, apply, at, find, frame_view, has, header_view,
    matrix, titlebar_view, width,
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

fn drawer_opens(brand: Embedded, dark: bool) -> Recording {
    let mut host = Host::new(brand, dark);
    host.size = SizeClass::Compact;
    host.open = false;
    let dark = host.dark;
    let mut r = Run::new(
        Runtime::new(host, frame_view, PHONE, Env::new(dark, 1.0)),
        HZ,
    );
    r.idle(1.0);
    r.step();
    r.act("tap toggle", |rt| Run::tap(rt, "toggle-sidebar"));
    r.play(SETTLE);
    r.act("tap scrim", |rt| Run::tap(rt, "nav-scrim"));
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

// Why: graphite's morph spring (0.11 s) moves the flying title about 24 pt
// on its first frame over this flight; the hand-off rule allows 2. A spring
// slow enough for the flight needs a longer graphite `motion.springs.morph`
// token (about 0.45 s), which is the theme's to set (named in the hand-off).
// Scaling it here as the collapse is scaled would slow the systemprompt
// brand's flight past a second.
const ALLOW: &[AllowRow] = &[
    AllowRow::new(
        "bad-handover",
        "title-slot/title",
        "row-select/graphite",
        "graphite's morph token is too short for the flight",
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
        cells.push(cell("drawer", brand, dark, drawer_opens));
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

// Reversal (U2): a change undone at 25, 50 and 75 percent of its travel
// carries on from where it is drawn, within a point of its own step.
const POINTS: [f32; 3] = [0.25, 0.5, 0.75];
const FRAME: f64 = 1.0 / HZ;

fn trace(
    rt: &mut Runtime<Host>,
    frames: usize,
    probe: &dyn Fn(&Runtime<Host>) -> Option<f32>,
) -> Vec<f32> {
    (0..frames)
        .filter_map(|_| {
            rt.frame(FRAME);
            probe(rt)
        })
        .collect()
}

fn largest_step(values: &[f32]) -> f32 {
    values
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

fn settle_frames() -> usize {
    (SETTLE * HZ) as usize
}

#[test]
fn collapse_reverses_mid_travel() {
    for (brand, dark) in matrix() {
        let mut rt = Runtime::new(
            Host::new(brand, dark),
            frame_view,
            DESKTOP,
            Env::new(dark, 1.0),
        );
        rt.frame(0.0);
        let open = width(&find(&rt, "sidebar"));
        for p in POINTS {
            let mut rt = Runtime::new(
                Host::new(brand, dark),
                frame_view,
                DESKTOP,
                Env::new(dark, 1.0),
            );
            rt.frame(0.0);
            Run::tap(&mut rt, "toggle-sidebar");
            let mut before = vec![open];
            while before.last().is_some_and(|w| *w > open * (1.0 - p)) {
                rt.frame(FRAME);
                before.push(width(&find(&rt, "sidebar")));
                assert!(
                    before.len() < settle_frames(),
                    "the collapse never reached {p}"
                );
            }
            toggle_animated(&mut rt);
            let mut reading = vec![];
            let after: Vec<f32> = (0..settle_frames())
                .map(|_| {
                    rt.frame(FRAME);
                    reading.push(find(&rt, "reading").rect[0]);
                    width(&find(&rt, "sidebar"))
                })
                .collect();
            let step = largest_step(&before);
            // The reading column re-centres with the sidebar as one motion:
            // it never moves further in a frame than the sidebar's edge.
            assert!(
                largest_step(&reading) <= step + 1.0,
                "the column jumps {}",
                largest_step(&reading)
            );
            let joined: Vec<f32> = before.iter().chain(&after).copied().collect();
            assert!(
                largest_step(&joined) <= step + 1.0,
                "{} {dark} at {p}: a jump of {} past a step of {step}",
                brand.id(),
                largest_step(&joined)
            );
            assert!(
                (after.last().copied().unwrap_or_default() - open).abs() < 0.5,
                "it opens again"
            );
        }
    }
}

#[test]
fn selection_reversal_flies_the_title_back_from_where_it_is() {
    for (brand, dark) in matrix() {
        for p in POINTS {
            let host = Host::new(brand, dark);
            let (first, second) = (
                format!("session-{}", host.ids[0].as_str()),
                format!("session-{}", host.ids[1].as_str()),
            );
            let header = format!("header-title-{}", host.ids[0].as_str());
            let back = format!("{first}/title-slot/title");
            let mut rt = Runtime::new(host, frame_view, DESKTOP, Env::new(dark, 1.0));
            rt.frame(0.0);
            let from = at(&rt, &back).rect[0];
            Run::tap(&mut rt, &first);
            rt.frame(FRAME);
            let to = find(&rt, &header).target[0];
            let mut before = vec![from];
            while before
                .last()
                .is_some_and(|x| (x - from).abs() < (to - from).abs() * p)
            {
                rt.frame(FRAME);
                before.push(find(&rt, &header).rect[0]);
                assert!(
                    before.len() < settle_frames(),
                    "the flight never reached {p}"
                );
            }
            // Selecting another session sends the first title home and flies
            // the second one up: both legs start from where they are drawn.
            Run::tap(&mut rt, &second);
            let after = trace(&mut rt, settle_frames(), &|rt: &Runtime<Host>| {
                rt.elements()
                    .into_iter()
                    .find(|e| e.path.ends_with(&back) && !e.exiting)
                    .map(|e| e.rect[0])
            });
            let step = largest_step(&before);
            let joined: Vec<f32> = before.iter().chain(&after).copied().collect();
            assert!(
                largest_step(&joined) <= step + 1.0,
                "{} {dark} at {p}: the title jumps {} past a step of {step}",
                brand.id(),
                largest_step(&joined)
            );
            assert!(
                (after.last().copied().unwrap_or_default() - from).abs() < 0.5,
                "it lands in its row"
            );
        }
    }
}

fn compact_host(brand: Embedded, dark: bool, open: bool) -> Runtime<Host> {
    let mut host = Host::new(brand, dark);
    host.size = SizeClass::Compact;
    host.open = open;
    let mut rt = Runtime::new(host, frame_view, PHONE, Env::new(dark, 1.0));
    rt.frame(0.0);
    rt
}

fn toggle_animated(rt: &mut Runtime<Host>) {
    rt.update(|host, tx| {
        tx.animated();
        apply(host, FrameIntent::ToggleSidebar);
    });
}

fn drawer_x(rt: &Runtime<Host>) -> Option<f32> {
    Some(find(rt, "nav-drawer").rect[0])
}

#[test]
fn the_drawer_reverses_mid_travel_both_ways() {
    for (brand, dark) in matrix() {
        for start_open in [false, true] {
            let rt = compact_host(brand, dark, start_open);
            let from = find(&rt, "nav-drawer").rect[0];
            let travel = width(&find(&rt, "nav-drawer"));
            for p in POINTS {
                let mut rt = compact_host(brand, dark, start_open);
                toggle_animated(&mut rt);
                let mut before = vec![from];
                while before.last().is_some_and(|x| (x - from).abs() < travel * p) {
                    rt.frame(FRAME);
                    before.push(find(&rt, "nav-drawer").rect[0]);
                    assert!(
                        before.len() < settle_frames(),
                        "the drawer never reached {p}"
                    );
                }
                let scrim = find(&rt, "nav-scrim").opacity;
                assert!(
                    scrim > 0.0 && scrim < 1.0,
                    "the scrim follows the drawer: {scrim}"
                );
                toggle_animated(&mut rt);
                let after = trace(&mut rt, settle_frames(), &drawer_x);
                let step = largest_step(&before);
                let joined: Vec<f32> = before.iter().chain(&after).copied().collect();
                assert!(
                    largest_step(&joined) <= step + 1.0,
                    "{} {dark} open={start_open} at {p}: a jump of {} past {step}",
                    brand.id(),
                    largest_step(&joined)
                );
                assert!((after.last().copied().unwrap_or_default() - from).abs() < 0.5);
            }
        }
    }
}

#[test]
fn an_edge_drag_follows_the_finger_and_springs_on_release() {
    for (brand, dark) in matrix() {
        let mut rt = compact_host(brand, dark, false);
        let travel = width(&find(&rt, "nav-drawer"));
        let mut t = 0.0;
        rt.touch(1, TouchPhase::Started, 2.0, 400.0, t);
        let mut xs = vec![];
        for i in 1..=10 {
            t += FRAME;
            let x = 2.0 + 20.0 * i as f32;
            rt.touch(1, TouchPhase::Moved, x, 400.0, t);
            rt.frame(FRAME);
            xs.push(find(&rt, "nav-drawer").rect[0]);
        }
        let last = *xs.last().unwrap_or(&0.0);
        assert!(
            (last - (200.0 - travel)).abs() < 2.0,
            "{} {dark}: the drawer's edge is under the finger: {last}",
            brand.id()
        );
        t += FRAME;
        rt.touch(1, TouchPhase::Ended, 202.0, 400.0, t);
        let after = trace(&mut rt, settle_frames(), &drawer_x);
        rt.update(|host, _| {
            assert!(
                host.drawer.is_some_and(|d| d.is_open()),
                "past half way it opens"
            )
        });
        let joined: Vec<f32> = xs.iter().chain(&after).copied().collect();
        // The finger moved 20 pt a frame; the release carries that speed on,
        // so the first free frames step about as far, never a jump.
        assert!(
            largest_step(&joined) <= 20.0 * 1.25,
            "no jump at release: {}",
            largest_step(&joined)
        );
        assert!(after.last().copied().unwrap_or(-1.0).abs() < 0.5);
    }
}

#[test]
fn a_pushed_page_keeps_the_edge_for_its_own_return() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    host.open = false;
    host.edge_drag = false;
    let mut rt = Runtime::new(host, frame_view, PHONE, Env::new(false, 1.0));
    rt.frame(0.0);
    rt.touch(1, TouchPhase::Started, 2.0, 400.0, 0.0);
    rt.touch(1, TouchPhase::Moved, 250.0, 400.0, 0.05);
    rt.touch(1, TouchPhase::Ended, 250.0, 400.0, 0.1);
    rt.frame(SETTLE);
    rt.update(|host, _| assert!(host.drawer.is_none_or(|d| !d.is_open())));
}
