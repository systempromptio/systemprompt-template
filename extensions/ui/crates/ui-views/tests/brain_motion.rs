// The Brain's motion through Rune's motion gate: a decision drawn in
// flight, the accepted card leaving as the queue closes over it and its
// count rolls, a refusal arriving in the card, and the facts arriving over
// their placeholders.

use systemprompt_harness::client::screen::brain::{BrainFailure, Load};
use systemprompt_ui_views::brain::proposal_key;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
use systemprompt_ui_views::frame::SizeClass;

use crate::brain_host::{BrainApp, settle_decision, view};
use crate::library_support::{HZ, REGULAR, Run, SETTLE, fixture, matrix, scheme};

fn start(app: BrainApp) -> Run<BrainApp> {
    let dark = app.dark;
    let mut r = Run::new(Runtime::new(app, view, REGULAR, Env::new(dark, 1.0)), HZ);
    r.idle(1.0);
    r.step();
    r
}

fn accept(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(BrainApp::new(brand, dark, SizeClass::Regular));
    r.act("decides", |rt| {
        Run::tap(rt, &format!("{}-a", proposal_key("p1")))
    });
    r.play(SETTLE);
    r.act("accepted", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            settle_decision(a, tx, Ok(()));
        });
    });
    r.play(SETTLE);
    r.rec
}

fn reject(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(BrainApp::new(brand, dark, SizeClass::Regular));
    r.act("decides", |rt| {
        Run::tap(rt, &format!("{}-r", proposal_key("p2")))
    });
    r.play(SETTLE);
    r.act("refused", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            settle_decision(a, tx, Err(BrainFailure::Conflict));
        });
    });
    r.play(SETTLE);
    r.rec
}

fn arrives(brand: Embedded, dark: bool) -> Recording {
    let mut app = BrainApp::new(brand, dark, SizeClass::Regular);
    app.page.facts = Load::Loading;
    let mut r = start(app);
    r.act("loaded", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            a.page.facts = Load::Ready(fixture::facts());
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
fn brain_motion_gate() {
    let mut cells = Vec::new();
    for (brand, dark) in matrix() {
        cells.push(cell("accept", brand, dark, accept));
        cells.push(cell("reject", brand, dark, reject));
        cells.push(cell("facts-arrive", brand, dark, arrives));
    }
    motion_gate::gate_rows(cells, ALLOW);
}
