// The inbox's motion through Rune's motion gate: a notice's title flying
// to its session's header, the same reversed half way, a notice turning
// read, and a toast arriving and leaving.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::notifications::notice_toast;

use crate::notifications_host::{InboxApp, view};
use crate::views_support::{BRAND, HZ, REGULAR, Run, SETTLE, matrix, scheme};

fn start(app: InboxApp) -> Run<InboxApp> {
    let dark = app.dark;
    let mut r = Run::new(Runtime::new(app, view, REGULAR, Env::new(dark, 1.0)), HZ);
    r.idle(1.0);
    r.step();
    r
}

fn open(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(InboxApp::new(brand, dark, SizeClass::Regular));
    r.act("open", |rt| Run::tap(rt, "notice-n1"));
    r.play(SETTLE);
    r.rec
}

fn open_reversed(brand: Embedded, dark: bool) -> Recording {
    let app = InboxApp::new(brand, dark, SizeClass::Regular);
    let at = f64::from(app.tokens().motion.morph.response());
    let mut r = start(app);
    r.act("open", |rt| Run::tap(rt, "notice-n1"));
    r.play(at);
    r.act("back to the inbox", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            a.opened = None;
        });
    });
    r.play(SETTLE);
    r.rec
}

fn read_one(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(InboxApp::new(brand, dark, SizeClass::Regular));
    r.act("read", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            a.model.notices[0].unread = false;
            a.model.unread = 1;
        });
    });
    r.play(SETTLE);
    r.rec
}

fn toast(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(InboxApp::new(brand, dark, SizeClass::Regular));
    r.act("arrives", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            let n = a.model.notices[1].clone();
            a.queue.push(notice_toast(&n), 0.0);
        });
    });
    r.play(SETTLE);
    r.act("dismissed", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            let ids: Vec<u64> = a.queue.shown().iter().map(|q| q.id).collect();
            for id in ids {
                a.queue.dismiss(id);
            }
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
    (
        format!("{name}/{}/{}", brand.id(), scheme(dark)),
        Box::new(move || record(brand, dark)),
    )
}

const ALLOW: &[AllowRow] = &[];

#[test]
fn notifications_motion_gate() {
    let mut cells = Vec::new();
    for (brand, dark) in matrix() {
        cells.push(cell("notice-open", brand, dark, open));
        cells.push(cell("notice-open-reversed", brand, dark, open_reversed));
        cells.push(cell("notice-read", brand, dark, read_one));
        cells.push(cell("toast", brand, dark, toast));
    }
    motion_gate::gate_rows(cells, ALLOW);
}

#[test]
fn opening_a_session_notice_flies_its_title_to_the_header() {
    let mut rt = Runtime::new(
        InboxApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    Run::tap(&mut rt, "notice-n1");
    rt.frame(1.0 / HZ);
    let flights = rt.matched_handovers();
    assert_eq!(flights.len(), 1, "{flights:?}");
    assert!(
        flights[0].from.ends_with("notice-n1-title") && flights[0].to.ends_with("header-title"),
        "{flights:?}"
    );
}
