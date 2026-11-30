// The live line's motion through Rune's motion gate: a sync starting,
// landing and failing, and the detail's content arriving over its skeleton.

use systemprompt_device::view::SyncErrorKind;
use systemprompt_harness::client::screen::governance::{Ago, SyncLine};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::PageLoad;

use crate::governance_host::{GovernanceApp, detail, line, view};
use crate::views_support::{HZ, REGULAR, Run, SETTLE, matrix, scheme};

fn start(app: GovernanceApp) -> Run<GovernanceApp> {
    let dark = app.dark;
    let mut r = Run::new(Runtime::new(app, view, REGULAR, Env::new(dark, 1.0)), HZ);
    r.idle(1.0);
    r.step();
    r
}

fn set(r: &mut Run<GovernanceApp>, what: &str, sync: SyncLine) {
    r.act(what, |rt| {
        rt.update(|a, tx| {
            tx.animated();
            a.detail.line = line(sync);
        });
    });
    r.play(SETTLE);
}

fn sync(brand: Embedded, dark: bool) -> Recording {
    let mut app = GovernanceApp::new(brand, dark, SizeClass::Regular);
    app.line_only = true;
    let mut r = start(app);
    set(&mut r, "starts", SyncLine::Syncing);
    set(&mut r, "lands", SyncLine::Synced { ago: Ago::JustNow });
    set(
        &mut r,
        "fails",
        SyncLine::Failed {
            kind: SyncErrorKind::Unreachable,
            ago: Ago::JustNow,
        },
    );
    r.rec
}

fn arrives(brand: Embedded, dark: bool) -> Recording {
    let mut app = GovernanceApp::new(brand, dark, SizeClass::Regular);
    app.detail = detail(PageLoad::Loading);
    let mut r = start(app);
    r.act("loaded", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            a.detail.load = PageLoad::Ready;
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

// Why: as the arriving rows' fade reaches full opacity Rune stops drawing
// them through a layer and draws them direct, and the text's edge pixels
// rasterise a shade apart; no element changes on that frame (a Rune
// rendering detail, reported in the hand-off).
const ALLOW: &[AllowRow] = &[AllowRow::new(
    "snap",
    "window",
    "detail-arrives",
    "rune 7b4354b render/layers/plan.rs:387 draws a group inline once its opacity reaches 1",
)
.max(4)];

#[test]
fn governance_motion_gate() {
    let mut cells = Vec::new();
    for (brand, dark) in matrix() {
        cells.push(cell("sync-line", brand, dark, sync));
        cells.push(cell("detail-arrives", brand, dark, arrives));
    }
    motion_gate::gate_rows(cells, ALLOW);
}
