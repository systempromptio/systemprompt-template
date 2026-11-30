// Every picker change runs through Rune's motion gate on the virtual clock
// in both brands and schemes: the panel opening, closing, closing half way
// through opening, and a chosen model's label flying to the composer's
// chip; the flight is one matched handover.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Key, Runtime};
use systemprompt_ui_views::pickers::PickerKind;

use crate::dp::{BRAND, DESKTOP, DpHost, MODEL_CHIP, Run, View, dp_view, press, run_at, settle};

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

fn open(r: &mut Run<DpHost>) {
    r.act("open", |rt| {
        rt.update(|h, tx| {
            tx.animated();
            h.picker.open(PickerKind::Model, MODEL_CHIP);
        });
    });
}

fn close(r: &mut Run<DpHost>) {
    r.act("close", |rt| {
        rt.update(|h, tx| {
            tx.animated();
            h.picker.close();
        });
    });
}

fn opening(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(DpHost::new(brand, dark, DESKTOP));
    open(&mut r);
    r.play(SETTLE);
    r.rec
}

fn closing(brand: Embedded, dark: bool) -> Recording {
    let mut host = DpHost::new(brand, dark, DESKTOP);
    host.picker.open(PickerKind::Model, MODEL_CHIP);
    let mut r = start(host);
    close(&mut r);
    r.play(SETTLE);
    r.rec
}

fn reversed(brand: Embedded, dark: bool) -> Recording {
    let host = DpHost::new(brand, dark, DESKTOP);
    let half = f64::from(host.tokens().motion.overlay.response()) / 2.0;
    let mut r = start(host);
    open(&mut r);
    r.play(half);
    close(&mut r);
    r.play(SETTLE);
    r.rec
}

fn chip_flight(brand: Embedded, dark: bool) -> Recording {
    let mut host = DpHost::new(brand, dark, DESKTOP);
    host.picker.open(PickerKind::Model, MODEL_CHIP);
    let mut r = start(host);
    r.act("choose", |rt| {
        rt.update(|h, tx| {
            tx.animated();
            h.picker.close();
            h.composer.model = Some("claude-opus".to_owned());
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

// Why: the composer's own chip changes its words in place (its owner is
// asked in the hand-off to carry the picker's matched id, which the host's
// stand-in chip carries here).
// Graphite's morph token is too short for a flight across the window, as
// the frame's and the composer's flights find.
const ALLOW: &[AllowRow] = &[
    AllowRow::new(
        "text-swap",
        "composer-footer/model-chip",
        "picker-chip-flight",
        "the composer chip swaps its words in place",
    )
    .max(4),
    AllowRow::new(
        "bad-handover",
        "picker-option-claude-opus",
        "picker-chip-flight/graphite",
        "graphite's morph token is too short for the flight",
    )
    .max(2),
    AllowRow::new(
        "pop-out",
        "picker-option-claude-opus",
        "picker-chip-flight/graphite",
        "follows the hand-off above",
    )
    .max(2),
    AllowRow::new(
        "jerk",
        "chip-claude-opus",
        "picker-chip-flight/graphite",
        "graphite's morph spring from rest across the window",
    )
    .max(20),
];

#[test]
fn picker_motion_gate() {
    let mut cells = Vec::new();
    for brand in Embedded::ALL {
        for dark in [false, true] {
            cells.push(cell("picker-open", brand, dark, opening));
            cells.push(cell("picker-close", brand, dark, closing));
            cells.push(cell("picker-open-reversed", brand, dark, reversed));
            cells.push(cell("picker-chip-flight", brand, dark, chip_flight));
        }
    }
    motion_gate::gate_rows(cells, ALLOW);
}

#[test]
fn choosing_a_model_flies_its_label_to_the_chip() {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.picker.open(PickerKind::Model, MODEL_CHIP);
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    let mut handed = rt
        .matched_handovers()
        .iter()
        .any(|m| m.from.contains("picker-option-claude-opus") && m.to.contains("chip-claude-opus"));
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
        handed |= rt.matched_handovers().iter().any(|m| {
            m.from.contains("picker-option-claude-opus") && m.to.contains("chip-claude-opus")
        });
    }
    rt.update(|h, _| assert_eq!(h.composer.model.as_deref(), Some("claude-opus")));
    assert!(handed, "the chosen label flies to the chip");
}
