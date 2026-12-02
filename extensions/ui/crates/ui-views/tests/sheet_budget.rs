// The grid's frame budget, measured: wall-clock time of a scroll step (the
// scroll, its commit, layout and scene paint in one Runtime::frame) down and
// across a 10,000 by 100 sheet, of a wheel frame, and of moving the active
// cell, in Rune's headless runtime (no GPU: the scene is built, not
// rasterised). Ignored by default; run with
// `--profile tour --ignored --nocapture --test-threads=1` (two timing runs
// side by side measure each other).

use std::time::Instant;

use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::sheet::SheetAccess;

use crate::sheet_support::{DT, SheetApp, VIEWPORT, app, large, run, tokens};

// Why: the budget numbers are the test's evidence, written where --nocapture
// shows them.
macro_rules! report {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        writeln!(std::io::stdout().lock(), $($arg)*).expect("stdout is writable");
    }};
}

const BUDGET_MS: f64 = 8.0;
const SAMPLES: usize = 240;

fn summary(name: &str, mut ms: Vec<f64>) -> f64 {
    ms.sort_by(f64::total_cmp);
    let at = |q: f64| ms[((ms.len() as f64 * q).ceil() as usize).clamp(1, ms.len()) - 1];
    let p95 = at(0.95);
    report!(
        "{name}: n={} p50={:.3}ms p95={:.3}ms max={:.3}ms",
        ms.len(),
        at(0.5),
        p95,
        ms[ms.len() - 1]
    );
    p95
}

fn timed(rt: &mut Runtime<SheetApp>, act: impl FnOnce(&mut Runtime<SheetApp>)) -> f64 {
    let at = Instant::now();
    act(rt);
    rt.frame(DT);
    at.elapsed().as_secs_f64() * 1000.0
}

fn sheet() -> Runtime<SheetApp> {
    let mut rt = run(app(vec![large(10_000, 100, 10)], SheetAccess::Edit));
    rt.update(|_, tx| tx.focus("sheet-grid", false));
    for _ in 0..10 {
        rt.frame(DT);
    }
    rt
}

#[test]
#[ignore = "a timing run: --profile tour --ignored --nocapture"]
fn a_scroll_step_through_ten_thousand_rows_is_inside_the_budget() {
    let mut rt = sheet();
    report!("elements mounted: {}", rt.elements().len());
    let step = tokens().layout.row * 2.0;
    let mut down = Vec::new();
    for _ in 0..SAMPLES {
        down.push(timed(&mut rt, |rt| {
            rt.update(move |s, _| s.sheet.scroll_by(0.0, step));
        }));
    }
    let p95 = summary("scroll step (two rows)", down);
    let mut pages = Vec::new();
    for _ in 0..SAMPLES / 4 {
        pages.push(timed(&mut rt, |rt| {
            rt.update(|s, _| s.sheet.scroll_by(0.0, VIEWPORT.1));
        }));
    }
    summary("scroll step (a page)", pages);
    let mut across = Vec::new();
    for _ in 0..SAMPLES / 2 {
        across.push(timed(&mut rt, |rt| {
            rt.update(move |s, _| s.sheet.scroll_by(step, 0.0));
        }));
    }
    let side = summary("scroll step (sideways)", across);
    let mut wheel = Vec::new();
    for _ in 0..SAMPLES {
        wheel.push(timed(&mut rt, |rt| {
            rt.wheel_xy(VIEWPORT.0 / 2.0, VIEWPORT.1 / 2.0, 0.0, -step);
        }));
    }
    let wheeled = summary("wheel frame", wheel);
    report!("elements mounted after: {}", rt.elements().len());
    assert!(p95 < BUDGET_MS, "scroll p95 {p95}ms");
    assert!(side < BUDGET_MS, "sideways p95 {side}ms");
    assert!(wheeled < BUDGET_MS, "wheel p95 {wheeled}ms");
}

#[test]
#[ignore = "a timing run: --profile tour --ignored --nocapture"]
fn moving_the_active_cell_is_inside_the_budget() {
    let mut rt = sheet();
    let mut ms = Vec::new();
    for i in 0..SAMPLES {
        let key = if i % 40 < 20 { Key::Down } else { Key::Right };
        ms.push(timed(&mut rt, |rt| {
            rt.key(KeyEvent {
                key,
                mods: Mods::default(),
            });
        }));
    }
    let p95 = summary("arrow key", ms);
    assert!(p95 < BUDGET_MS, "arrow p95 {p95}ms");
}
