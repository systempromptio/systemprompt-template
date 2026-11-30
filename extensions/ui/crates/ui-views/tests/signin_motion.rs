// The sign-in flow's motion through Rune's motion gate: a step sliding in
// and its reversal half way, the same under reduced motion, and the brand
// mark flying to the sidebar head on success, reversed half way.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::SignInStage;

use crate::signin_host::{SignInHost, view};
use crate::views_support::{HZ, REGULAR, Run, SETTLE, matrix, scheme};

fn start(host: SignInHost) -> Run<SignInHost> {
    let dark = host.dark;
    let mut r = Run::new(Runtime::new(host, view, REGULAR, Env::new(dark, 1.0)), HZ);
    r.idle(1.0);
    r.step();
    r
}

fn half(host: &SignInHost) -> f64 {
    f64::from(host.tokens().motion.overlay.response()) / 2.0
}

fn slide(brand: Embedded, dark: bool, reduced: bool) -> Recording {
    let mut host = SignInHost::new(brand, dark, SizeClass::Regular);
    host.reduced = reduced;
    let mut r = start(host);
    r.act("begin", |rt| Run::tap(rt, "begin"));
    r.play(SETTLE);
    r.rec
}

fn slide_reversed(brand: Embedded, dark: bool) -> Recording {
    let host = SignInHost::new(brand, dark, SizeClass::Regular);
    let at = half(&host);
    let mut r = start(host);
    r.act("begin", |rt| Run::tap(rt, "begin"));
    r.play(at);
    r.act("back", |rt| {
        rt.update(|h, tx| {
            tx.animated();
            h.stage = SignInStage::Welcome;
        });
    });
    r.play(SETTLE);
    r.rec
}

fn success_host(brand: Embedded, dark: bool) -> SignInHost {
    let mut host = SignInHost::new(brand, dark, SizeClass::Regular);
    host.stage = SignInStage::Success {
        instance: "Production".to_owned(),
    };
    host
}

fn flight(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(success_host(brand, dark));
    r.act("continue", |rt| Run::tap(rt, "continue"));
    r.play(SETTLE);
    r.rec
}

fn flight_reversed(brand: Embedded, dark: bool) -> Recording {
    let host = success_host(brand, dark);
    let at = f64::from(host.tokens().motion.morph.response()) / 2.0;
    let mut r = start(host);
    r.act("continue", |rt| Run::tap(rt, "continue"));
    r.play(at);
    r.act("signed out again", |rt| {
        rt.update(|h, tx| {
            tx.animated();
            h.signed_in = false;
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

// Why: under reduced motion Rune lands layout at once and keeps only the
// fade, so the surface takes the new step's height in one frame by design;
// these rows apply to the reduced cells alone.
const ALLOW: &[AllowRow] = &[
    AllowRow::new(
        "jump",
        "signin-card",
        "step-slide-reduced",
        "reduced motion lands the surface's height at once",
    ),
    AllowRow::new(
        "jump",
        "signin-top",
        "step-slide-reduced",
        "reduced motion lands the step's height at once",
    ),
    // Why: a flight turned back half way hands the mark's velocity to the
    // return flight, so it carries on a few points before turning: Rune's
    // matched handover keeps velocity by design, and graphite's short morph
    // spring lands the return's first frame a step past the handover.
    AllowRow::new(
        "reversal",
        "signin-mark",
        "mark-flight-reversed",
        "the return flight keeps the outbound velocity",
    )
    .max(4),
    AllowRow::new(
        "bad-handover",
        "brand-mark",
        "mark-flight-reversed/graphite",
        "graphite's morph spring outruns the return's first frame",
    )
    .max(2),
    AllowRow::new(
        "pop-out",
        "brand-mark",
        "mark-flight-reversed/graphite",
        "follows the handover above",
    )
    .max(2),
];

#[test]
fn signin_motion_gate() {
    let mut cells = Vec::new();
    for (brand, dark) in matrix() {
        cells.push(cell("step-slide", brand, dark, |b, d| slide(b, d, false)));
        cells.push(cell("step-slide-reduced", brand, dark, |b, d| {
            slide(b, d, true)
        }));
        cells.push(cell("step-slide-reversed", brand, dark, slide_reversed));
        cells.push(cell("mark-flight", brand, dark, flight));
        cells.push(cell("mark-flight-reversed", brand, dark, flight_reversed));
    }
    motion_gate::gate_rows(cells, ALLOW);
}

#[test]
fn success_flies_the_mark_to_the_sidebar_head() {
    let host = success_host(Embedded::Systemprompt, false);
    let mut rt = Runtime::new(host, view, REGULAR, Env::new(false, 1.0));
    rt.frame(0.0);
    Run::tap(&mut rt, "continue");
    rt.frame(1.0 / HZ);
    let flights = rt.matched_handovers();
    assert_eq!(flights.len(), 1, "one flight: {flights:?}");
    assert!(
        flights[0].from.ends_with("signin-mark"),
        "from {}",
        flights[0].from
    );
    assert!(
        flights[0].to.ends_with("brand-mark"),
        "to {}",
        flights[0].to
    );
}
