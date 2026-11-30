// Settings' motion through Rune's motion gate: a section pushed at Compact
// and popped back, each reversed half way, with the row's title flying to
// the page header; a save that is refused and rolls back; and a scheme
// change. Then the keyboard path: a push moves focus to the heading and
// Back returns it to the row.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Key, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::settings::{SECTION_HEADING, SaveState, SettingsSection, ThemeChoice};

use crate::settings_host::{SettingsApp, view};
use crate::views_support::{
    BRAND, COMPACT, HZ, REGULAR, Run, SETTLE, focused, matrix, press, run, scheme, settle,
};

fn start(app: SettingsApp, window: (f32, f32)) -> Run<SettingsApp> {
    let dark = app.dark;
    let mut r = Run::new(Runtime::new(app, view, window, Env::new(dark, 1.0)), HZ);
    r.idle(1.0);
    r.step();
    r
}

fn compact(brand: Embedded, dark: bool) -> SettingsApp {
    SettingsApp::new(brand, dark, SizeClass::Compact, COMPACT.0)
}

fn half(app: &SettingsApp) -> f64 {
    f64::from(app.tokens().motion.overlay.response())
}

fn push(brand: Embedded, dark: bool) -> Recording {
    let mut r = start(compact(brand, dark), COMPACT);
    r.act("open permissions", |rt| Run::tap(rt, "section-permissions"));
    r.play(SETTLE);
    r.act("back", |rt| Run::tap(rt, "settings-back"));
    r.play(SETTLE);
    r.rec
}

fn push_reversed(brand: Embedded, dark: bool) -> Recording {
    let app = compact(brand, dark);
    let at = half(&app);
    let mut r = start(app, COMPACT);
    r.act("open permissions", |rt| Run::tap(rt, "section-permissions"));
    r.play(at);
    r.act("back half way", |rt| Run::tap(rt, "settings-back"));
    r.play(SETTLE);
    r.rec
}

fn rollback(brand: Embedded, dark: bool) -> Recording {
    let mut app = SettingsApp::new(brand, dark, SizeClass::Regular, REGULAR.0);
    app.section = Some(SettingsSection::Appearance);
    let mut r = start(app, REGULAR);
    r.act("pick dark", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            a.theme = ThemeChoice::Dark;
            a.saves.set("scheme", SaveState::Saving);
        });
    });
    r.play(SETTLE);
    r.act("refused", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            a.theme = ThemeChoice::System;
            a.saves.set(
                "scheme",
                SaveState::Refused {
                    cause: "The instance policy fixes the scheme".to_owned(),
                },
            );
        });
    });
    r.play(SETTLE);
    r.rec
}

fn scheme_change(brand: Embedded, dark: bool) -> Recording {
    let mut app = SettingsApp::new(brand, dark, SizeClass::Regular, REGULAR.0);
    app.section = Some(SettingsSection::Appearance);
    let mut r = start(app, REGULAR);
    r.act("flip scheme", |rt| {
        rt.update(|a, tx| {
            tx.animated();
            a.dark = !a.dark;
        });
    });
    r.play(SETTLE);
    r.rec
}

fn reduced(brand: Embedded, dark: bool) -> Recording {
    let mut app = compact(brand, dark);
    app.reduced = true;
    let mut r = start(app, COMPACT);
    r.act("open permissions", |rt| Run::tap(rt, "section-permissions"));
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

// Why: a page turned back half way leaves through Rune's presence exit,
// which restarts its curve from rest rather than carrying the entrance's
// velocity, so the turn is one sharp step; and the title's return flight
// keeps the outbound flight's velocity, so it carries on a few points before
// turning. Both are Rune behaviours, reported in the hand-off.
const ALLOW: &[AllowRow] = &[
    AllowRow::new(
        "jerk",
        "settings-page-permissions",
        "section-push-reversed",
        "Rune's presence exit restarts from rest",
    )
    .max(12),
    AllowRow::new(
        "reversal",
        "section-permissions-title",
        "section-push-reversed",
        "rune 7b4354b flights.rs:387 hands a reversed flight its outbound velocity",
    )
    .max(12),
];

#[test]
fn settings_motion_gate() {
    let mut cells = Vec::new();
    for (brand, dark) in matrix() {
        cells.push(cell("section-push", brand, dark, push));
        cells.push(cell("section-push-reversed", brand, dark, push_reversed));
        cells.push(cell("save-rollback", brand, dark, rollback));
        cells.push(cell("scheme-change", brand, dark, scheme_change));
        cells.push(cell("section-push-reduced", brand, dark, reduced));
    }
    motion_gate::gate_rows(cells, ALLOW);
}

#[test]
fn the_row_title_flies_to_the_page_header_and_back() {
    let mut rt = Runtime::new(compact(BRAND, false), view, COMPACT, Env::new(false, 1.0));
    rt.frame(0.0);
    Run::tap(&mut rt, "section-permissions");
    rt.frame(1.0 / HZ);
    let opened = crate::views_support::read(&mut rt, |a| a.section);
    let out = rt.matched_handovers();
    assert_eq!(opened, Some(SettingsSection::Permissions));
    assert_eq!(out.len(), 1, "{out:?}");
    assert!(out[0].to.ends_with(SECTION_HEADING), "{}", out[0].to);
    settle(&mut rt);
    Run::tap(&mut rt, "settings-back");
    rt.frame(1.0 / HZ);
    let back = rt.matched_handovers();
    assert!(
        back.iter()
            .any(|h| h.to.ends_with("section-permissions-title")),
        "{back:?}"
    );
}

#[test]
fn a_push_focuses_the_heading_and_back_returns_to_the_row() {
    let mut rt = run(compact(BRAND, false), view, COMPACT, false);
    for _ in 0..12 {
        if focused(&rt).as_deref() == Some("section-account") {
            break;
        }
        press(&mut rt, Key::Tab);
    }
    // The section list is one focus group: Tab enters it, arrows move in it.
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("section-permissions"));
    press(&mut rt, Key::Text(" ".into()));
    settle(&mut rt);
    assert_eq!(
        focused(&rt).as_deref(),
        Some(SECTION_HEADING),
        "the pushed page's heading takes focus"
    );
    for _ in 0..60 {
        if focused(&rt).as_deref() == Some("settings-back") {
            break;
        }
        press(&mut rt, Key::Tab);
    }
    press(&mut rt, Key::Text(" ".into()));
    settle(&mut rt);
    assert_eq!(
        focused(&rt).as_deref(),
        Some("section-permissions"),
        "focus returns to the row"
    );
}
