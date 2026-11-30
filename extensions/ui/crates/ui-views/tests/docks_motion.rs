// Every dock change runs through Rune's motion gate on the virtual clock in
// both brands and schemes: a request rising, the rise reversed half way, an
// approval resolving into its transcript row, that flight reversed half
// way (the card flying back), and the queue moving up. Reduced motion has
// its own test: Rune snaps layout there, which the gate would read as jumps.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
use systemprompt_ui_views::docks::DockIntent;
use systemprompt_ui_views::transcript::RowRef;

use crate::dp::{BRAND, DESKTOP, DpHost, Run, View, apply_d, dp_view, run_at, settle};
use crate::requests::request;

const HZ: f64 = 120.0;
// Why: long enough for the slowest motion token any brand declares to land.
const SETTLE: f64 = 2.0;

fn start(host: DpHost) -> Run<DpHost> {
    let dark = host.dark;
    let mut r = Run::new(
        Runtime::new(host, dp_view as View, DESKTOP, Env::new(dark, 1.0)),
        HZ,
    );
    r.idle(1.0);
    r.step();
    r
}

fn arrive(r: &mut Run<DpHost>, call: &'static str) {
    r.act("request arrives", move |rt| {
        rt.update(move |h, tx| {
            tx.animated();
            h.dock
                .push_approval(call, request("Read .env", ".env", &[".env"]));
        });
    });
}

fn rise(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(DpHost::new(brand, dark, DESKTOP));
    arrive(&mut r, "call_1");
    r.play(SETTLE);
    r.rec
}

// Why: withdrawn at half the overlay's travel (the run stopped), the dock
// must turn back from where it is, with no jump.
fn rise_reversed(brand: Embedded, dark: bool) -> Recording {
    let host = DpHost::new(brand, dark, DESKTOP);
    let half = f64::from(host.tokens().motion.overlay.response()) / 2.0;
    let mut r = start(host);
    arrive(&mut r, "call_1");
    r.play(half);
    r.act("request withdrawn", |rt| {
        rt.update(|h, tx| {
            tx.animated();
            h.dock.requests.clear();
        });
    });
    r.play(SETTLE);
    r.rec
}

fn confirm(rt: &mut Runtime<DpHost>, call: String) {
    rt.update(move |h, tx| {
        tx.animated();
        if let Some(approval) = h.dock.confirm(&call) {
            h.transcript.approvals.push(approval);
        }
    });
}

fn resolve_with(brand: Embedded, dark: bool, reverse: bool) -> Recording {
    let (host, call) = DpHost::approval(brand, dark, DESKTOP);
    let half = f64::from(host.tokens().motion.morph.response()) / 2.0;
    let mut r = start(host);
    let c = call.clone();
    r.act("approve", move |rt| {
        rt.update(move |h, _| apply_d(h, DockIntent::Approve(RowRef(c))))
    });
    r.play(0.4);
    let c = call.clone();
    r.act("server confirms", move |rt| confirm(rt, c));
    if reverse {
        r.play(half);
        r.act("confirmation withdrawn", |rt| {
            rt.update(|h, tx| {
                tx.animated();
                if let Some(a) = h.transcript.approvals.pop() {
                    h.dock.restore(a, "The run could not resume");
                }
            });
        });
    }
    r.play(SETTLE);
    r.rec
}

fn resolve(brand: Embedded, dark: bool) -> Recording {
    resolve_with(brand, dark, false)
}

fn resolve_reversed(brand: Embedded, dark: bool) -> Recording {
    resolve_with(brand, dark, true)
}

fn queue(brand: Embedded, dark: bool) -> Recording {
    let (mut host, call) = DpHost::approval(brand, dark, DESKTOP);
    host.dock
        .push_approval("call_9", request("Edit src/main.rs", "src/main.rs", &[]));
    host.dock
        .push_approval("call_10", request("Run cargo test", "cargo test", &[]));
    let mut r = start(host);
    r.act("head resolves", move |rt| confirm(rt, call));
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

// Why: the approval card flies on its own morph token (the card is the
// transcript's), and graphite's is too short for a flight whose landing row
// moves as the dock leaves: it passes its rest by a few points. A flight
// reversed mid-air re-enters a stack still springing back, so Rune's
// handover finds the target a step off on its first frame.
const ALLOW: &[AllowRow] = &[
    AllowRow::new(
        "overshoot",
        "approval-card",
        "/graphite/",
        "graphite's morph token over a moving landing row",
    )
    .max(4),
    AllowRow::new(
        "bad-handover",
        "approval-card",
        "dock-resolve-reversed",
        "flight reversed into a stack still springing",
    )
    .max(4),
    AllowRow::new(
        "pop-out",
        "approval-card",
        "dock-resolve-reversed",
        "follows the hand-off above",
    )
    .max(4),
    AllowRow::new(
        "lands-unseen",
        "dock-approval",
        "dock-resolve-reversed",
        "the dock's foot re-enters under the stack's clip",
    )
    .max(4),
];

#[test]
fn dock_motion_gate() {
    let mut cells = Vec::new();
    for brand in Embedded::ALL {
        for dark in [false, true] {
            cells.push(cell("dock-rise", brand, dark, rise));
            cells.push(cell("dock-rise-reversed", brand, dark, rise_reversed));
            cells.push(cell("dock-resolve", brand, dark, resolve));
            cells.push(cell("dock-resolve-reversed", brand, dark, resolve_reversed));
            cells.push(cell("dock-queue-reflow", brand, dark, queue));
        }
    }
    motion_gate::gate_rows(cells, ALLOW);
}

// The resolve flight is one matched handover from the dock to the
// transcript row, and the card is never in the tree twice.
#[test]
fn resolving_is_one_matched_flight() {
    let (host, call) = DpHost::approval(BRAND, false, DESKTOP);
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    let c = call.clone();
    rt.update(move |h, _| apply_d(h, DockIntent::Approve(RowRef(c))));
    settle(&mut rt);
    confirm(&mut rt, call.clone());
    let key = format!("approval-card-{call}");
    let mut handed = false;
    for _ in 0..240 {
        rt.frame(1.0 / 60.0);
        let live = rt
            .elements()
            .iter()
            .filter(|e| e.key.as_deref() == Some(key.as_str()) && !e.exiting)
            .count();
        assert!(live <= 1, "the card is drawn in two places");
        handed |= rt
            .matched_handovers()
            .iter()
            .any(|m| m.from.contains("dock") && m.to.contains("transcript"));
    }
    assert!(handed, "the card flies from the dock into the transcript");
    let card = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key.as_str()) && !e.exiting);
    assert!(
        card.is_some_and(|c| !c.path.contains("dock-region")),
        "it lands in the transcript"
    );
}

// Under reduced motion the rise does not travel.
#[test]
fn reduced_motion_rise_does_not_travel() {
    let mut rt = run_at(DpHost::new(BRAND, false, DESKTOP), DESKTOP);
    rt.set_system_reduced_motion(true);
    rt.frame(1.0 / 60.0);
    rt.update(|h, tx| {
        tx.animated();
        h.dock
            .push_approval("call_1", request("Read .env", ".env", &[]));
    });
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
        if let Some(head) = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("dock-head-call_1"))
        {
            assert!(
                (head.rect[1] - head.target[1]).abs() < 0.5,
                "the dock travels under reduced motion"
            );
        }
    }
}
