// The composer's motion through Rune's motion gate: an attachment entering
// and leaving, and the first send carrying the composer from the centre of
// an empty session to the dock as one matched flight, reversed half way.

use std::path::PathBuf;

use systemprompt_engine::run::AttachmentInput;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime, TextEdit};
use systemprompt_ui_views::composer::COMPOSER_MATCH;

use crate::conv::{BRAND, DESKTOP, Run, SessionHost, View, session_view};

const HZ: f64 = 120.0;
const SETTLE: f64 = 2.0;

fn start(host: SessionHost) -> Run<SessionHost> {
    let dark = host.dark;
    let mut r = Run::new(
        Runtime::new(host, session_view as View, DESKTOP, Env::new(dark, 1.0)),
        HZ,
    );
    r.idle(1.0);
    r.step();
    r
}

fn attach(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(SessionHost::new(brand, dark));
    r.act("attach", |rt| {
        rt.update(|h, tx| {
            tx.animated();
            h.composer
                .attachments
                .push(AttachmentInput::Path(PathBuf::from("src/auth/login.rs")));
        })
    });
    r.play(SETTLE);
    r.act("remove", |rt| Run::tap(rt, "remove"));
    r.play(SETTLE);
    r.rec
}

fn empty_host(brand: Embedded, dark: bool) -> SessionHost {
    let mut host = SessionHost::new(brand, dark);
    host.empty = true;
    host.transcript = Default::default();
    host.transcript.load = systemprompt_ui_views::transcript::Load::Ready;
    host.composer.draft = TextEdit::new("Explain this project");
    host
}

fn flight(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(empty_host(brand, dark));
    r.act("send", |rt| Run::tap(rt, "send"));
    r.play(SETTLE);
    r.rec
}

fn flight_reversed(brand: Embedded, dark: bool) -> Recording {
    let host = empty_host(brand, dark);
    let half = f64::from(host.tokens().motion.morph.response()) / 2.0;
    let mut r = start(host);
    r.act("send", |rt| Run::tap(rt, "send"));
    r.play(half);
    r.act("back to empty", |rt| {
        rt.update(|h, tx| {
            tx.animated();
            h.empty = true;
        })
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

// Why: graphite's morph spring is timed for short travel and outruns the
// first recorded frame of a flight across the page, as the frame's title
// flight records; the spring is a theme token (reported in the hand-off).
// Inside the frame the reversed flight retargets in graphite's dark cell as
// well, so the flight rows hold eight rather than six. Rune-kit lands a
// disabled button's dim at once while the fill's colour springs, so Send's
// quiet disabled fill turning into the accent reads to the gate as a step
// out and back; both are reported in the hand-off.
const ALLOW: &[AllowRow] = &[
    AllowRow::new(
        "bad-handover",
        "composer-surface",
        "flight",
        "graphite's morph spring outruns the first frame",
    )
    .max(8),
    AllowRow::new(
        "pop-out",
        "composer-surface",
        "flight",
        "follows the hand-off above",
    )
    .max(8),
    AllowRow::new(
        "flash",
        "composer-footer/send",
        "attachment",
        "rune-kit's disabled dim lands at once while the fill springs",
    )
    .max(4),
    AllowRow::new(
        "jerk",
        "composer-surface",
        "flight",
        "graphite's morph spring from rest over the page",
    )
    .max(4),
];

#[test]
fn composer_motion_gate() {
    let mut cells = Vec::new();
    for brand in Embedded::ALL {
        for dark in [false, true] {
            cells.push(cell("attachment", brand, dark, attach));
            cells.push(cell("composer-flight", brand, dark, flight));
            cells.push(cell(
                "composer-flight-reversed",
                brand,
                dark,
                flight_reversed,
            ));
        }
    }
    motion_gate::gate_rows(cells, ALLOW);
}

#[test]
fn the_first_send_flies_the_composer_to_the_dock() {
    let host = empty_host(BRAND, false);
    let mut rt = Runtime::new(host, session_view as View, DESKTOP, Env::new(false, 1.0));
    rt.frame(0.0);
    Run::tap(&mut rt, "send");
    rt.frame(1.0 / HZ);
    let flights = rt.matched_handovers();
    assert_eq!(flights.len(), 1, "one flight: {flights:?}");
    assert!(
        flights[0].from.contains("/reading/empty-session/"),
        "leaves the empty session in the frame: {}",
        flights[0].from
    );
    assert!(
        flights[0].to.contains("/reading/composer-dock/"),
        "lands on the frame's dock: {}",
        flights[0].to
    );
    let _ = COMPOSER_MATCH;
}

#[test]
fn reduced_motion_sends_without_a_flight() {
    let host = empty_host(BRAND, false);
    let mut rt = Runtime::new(host, session_view as View, DESKTOP, Env::new(false, 1.0));
    rt.set_system_reduced_motion(true);
    rt.frame(0.0);
    Run::tap(&mut rt, "send");
    rt.frame(1.0 / HZ);
    assert!(rt.matched_handovers().is_empty());
}
