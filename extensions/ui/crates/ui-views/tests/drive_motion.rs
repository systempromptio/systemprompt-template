// The Drive's motion through Rune's motion gate: a folder opening in place
// with its children staggered, a document's glyph and name flying to the
// preview header and home again, and the sync's figures rolling; the zoom
// reversed at half way; and reduced motion as its own variant.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
use systemprompt_ui_views::drive::{PREVIEW_HEADING_KEY, entry_key, preview_match};
use systemprompt_ui_views::frame::SizeClass;

use crate::drive_host::{DriveApp, view};
use crate::library_support::{BRAND, HZ, REGULAR, Run, SETTLE, find, matrix, scheme};

fn start(app: DriveApp) -> Run<DriveApp> {
    let dark = app.dark;
    let mut r = Run::new(Runtime::new(app, view, REGULAR, Env::new(dark, 1.0)), HZ);
    r.idle(1.0);
    r.step();
    r
}

fn disclosure(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(DriveApp::new(brand, dark, SizeClass::Regular));
    r.act("opens", |rt| {
        Run::tap(rt, &format!("{}/disclosure", entry_key("design")))
    });
    r.play(SETTLE);
    r.act("shuts", |rt| {
        Run::tap(rt, &format!("{}/disclosure", entry_key("design")))
    });
    r.play(SETTLE);
    r.rec
}

fn zoom(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(DriveApp::new(brand, dark, SizeClass::Regular));
    r.act("opens", |rt| Run::tap(rt, &entry_key("msa")));
    r.play(SETTLE);
    r.act("closes", |rt| Run::tap(rt, "preview-close"));
    r.play(SETTLE);
    r.rec
}

fn figures(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(DriveApp::new(brand, dark, SizeClass::Regular));
    r.act("rolls", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            a.page.sync.items = 13;
            a.page.sync.bytes += 512 * 1024;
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

// Why: as the preview's text finishes fading in Rune stops drawing it
// through a layer and draws it direct (rune crates/rune/src/runtime/paint/
// build/layers.rs:83, a presented opacity strictly between 0 and 1 takes a
// layer), and its edge pixels rasterise a shade apart; no element changes
// on that frame. The details and revisions in the meta role meet it in both
// brands' dark scheme.
const ALLOW: &[AllowRow] = &[AllowRow::new(
    "snap",
    "",
    "zoom/systemprompt/dark|zoom/graphite/dark",
    "the end of a fade switches text from layer to direct drawing",
)
.max(4)];

#[test]
fn drive_motion_gate() {
    let mut cells = Vec::new();
    for (brand, dark) in matrix() {
        cells.push(cell("disclosure", brand, dark, disclosure));
        cells.push(cell("zoom", brand, dark, zoom));
        cells.push(cell("sync-figures", brand, dark, figures));
    }
    motion_gate::gate_rows(cells, ALLOW);
}

#[test]
fn opening_a_document_is_one_flight_from_its_row() {
    let mut rt = Runtime::new(
        DriveApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    Run::tap(&mut rt, &entry_key("msa"));
    rt.frame(1.0 / HZ);
    let flights = rt.matched_handovers();
    assert_eq!(flights.len(), 1, "{flights:?}");
    assert!(
        flights[0].from.contains(&entry_key("msa")),
        "{}",
        flights[0].from
    );
    assert!(
        flights[0].to.contains(PREVIEW_HEADING_KEY),
        "{}",
        flights[0].to
    );
    assert!(preview_match("msa").starts_with("drive-doc/"));
}

const FRAME: f64 = 1.0 / HZ;

fn largest_step(values: &[f32]) -> f32 {
    values
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn the_zoom_reverses_half_way_from_where_it_is() {
    for (brand, dark) in matrix() {
        let mut rt = Runtime::new(
            DriveApp::new(brand, dark, SizeClass::Regular),
            view,
            REGULAR,
            Env::new(dark, 1.0),
        );
        rt.frame(0.0);
        let row_ident = format!("{}/ident-slot/ident", entry_key("msa"));
        let from = rt
            .elements()
            .into_iter()
            .find(|e| e.path.ends_with(&row_ident) && !e.exiting)
            .map(|e| e.rect[0])
            .unwrap_or_else(|| panic!("no {row_ident}"));
        Run::tap(&mut rt, &entry_key("msa"));
        rt.frame(FRAME);
        let to = find(&rt, PREVIEW_HEADING_KEY).target[0];
        let mut before = vec![from];
        while before
            .last()
            .is_some_and(|x| (x - from).abs() < (to - from).abs() * 0.5)
        {
            rt.frame(FRAME);
            before.push(find(&rt, PREVIEW_HEADING_KEY).rect[0]);
            assert!(
                before.len() < (SETTLE * HZ) as usize,
                "the flight never reached half way"
            );
        }
        Run::tap(&mut rt, "preview-close");
        let mut after = Vec::new();
        for _ in 0..(SETTLE * HZ) as usize {
            rt.frame(FRAME);
            if let Some(e) = rt
                .elements()
                .into_iter()
                .find(|e| e.path.ends_with(&row_ident) && !e.exiting)
            {
                after.push(e.rect[0]);
            }
        }
        let step = largest_step(&before);
        let joined: Vec<f32> = before.iter().chain(&after).copied().collect();
        assert!(
            largest_step(&joined) <= step + 1.0,
            "{} {dark}: the name jumps {} past a step of {step}",
            brand.id(),
            largest_step(&joined)
        );
        assert!(
            (after.last().copied().unwrap_or_default() - from).abs() < 0.5,
            "it lands in its row"
        );
    }
}

#[test]
fn reduced_motion_opens_the_preview_without_a_flight() {
    let mut rt = Runtime::new(
        DriveApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        Env::new(false, 1.0),
    );
    rt.set_system_reduced_motion(true);
    rt.frame(0.0);
    Run::tap(&mut rt, &entry_key("msa"));
    rt.frame(1.0 / HZ);
    assert!(rt.matched_handovers().is_empty());
    Run::tap(&mut rt, &format!("{}/disclosure", entry_key("design")));
    // Why: under reduced motion a change lands within the short fade's
    // 150 ms, so by then no row is still on its way.
    for _ in 0..(0.16 * HZ) as usize {
        rt.frame(1.0 / HZ);
    }
    let moving: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("drive-rows/") && (e.rect[1] - e.target[1]).abs() > 0.5)
        .map(|e| e.path)
        .collect();
    assert!(
        moving.is_empty(),
        "no row travels under reduced motion: {moving:?}"
    );
}
