//! The frame budget, measured.
//!
//! Wall-clock time of a keystroke (the key, its commit, layout and scene
//! paint in one `Runtime::frame`) in the middle of the 50-page document, of
//! Return there, and of a scroll step, in Rune's headless runtime (no GPU:
//! the scene is built, not rasterised). And the alternative refused: the
//! whole document in one Rune text field. Ignored by default; run with
//! `--profile tour --ignored --nocapture`.

use std::time::Instant;

use super::fixture::fifty_pages;
use super::model::DocPos;
use super::state::BlockEditor;
use super::tests_input::{DT, FIELD, SCROLL, VIEWPORT, press, rig, settle};
use super::view::row_key;
use crate::size_class::SizeClass;
use crate::theme::rune::{Cx, El, Env, Key, Mods, Runtime, TextEdit, col, text_input};
use crate::theme::{Embedded, Tokens, UiTheme};
use crate::typography::TextRole;

// Why: the budget numbers are the test's evidence, written where --nocapture
// shows them.
macro_rules! report {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        writeln!(std::io::stdout().lock(), $($arg)*).expect("stdout is writable");
    }};
}
fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

const BUDGET_MS: f64 = 8.0;
const SAMPLES: usize = 120;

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

fn timed<S: 'static>(rt: &mut Runtime<S>, act: impl FnOnce(&mut Runtime<S>)) -> (f64, bool) {
    let commits = rt.stats.commits;
    let at = Instant::now();
    act(rt);
    rt.frame(DT);
    (
        at.elapsed().as_secs_f64() * 1000.0,
        rt.stats.commits > commits,
    )
}

fn middle() -> Runtime<BlockEditor> {
    let mut rt = rig(fifty_pages());
    rt.update(|s: &mut BlockEditor, tx| {
        s.doc.place(
            DocPos {
                block: 751,
                cell: 0,
                offset: 12,
            },
            false,
        );
        s.load();
        tx.scroll_into_view(row_key("ed", s.doc.blocks()[751].key));
        tx.focus(FIELD, false);
    });
    settle(&mut rt);
    rt
}

#[test]
#[ignore = "a timing run: --profile tour --ignored --nocapture"]
fn a_keystroke_in_the_middle_of_fifty_pages_is_inside_the_budget() {
    let mut rt = middle();
    let mounted = rt.elements().len();
    let mut ms = Vec::new();
    for _ in 0..SAMPLES {
        let (took, committed) = timed(&mut rt, |rt| {
            press(rt, Key::Text("a".into()), Mods::default());
        });
        assert!(committed);
        ms.push(took);
    }
    assert_eq!(rt.state.doc().caret().block, 751);
    report!("elements mounted: {mounted}");
    let p95 = summary("keystroke", ms);
    let mut enter = Vec::new();
    for _ in 0..SAMPLES / 4 {
        enter.push(timed(&mut rt, |rt| press(rt, Key::Enter, Mods::default())).0);
        rt.frame(DT);
    }
    summary("return (new block, rows rekeyed)", enter);
    assert!(p95 < BUDGET_MS, "keystroke p95 {p95}ms");
}

#[test]
#[ignore = "a timing run: --profile tour --ignored --nocapture"]
fn a_scroll_step_through_fifty_pages_is_inside_the_budget() {
    let mut rt = middle();
    let step = tokens().layout.row * 2.0;
    let mut y = 0.0;
    let mut ms = Vec::new();
    for _ in 0..SAMPLES * 2 {
        y += step;
        ms.push(
            timed(&mut rt, |rt| {
                rt.update(move |_, tx| tx.scroll_to_instant(SCROLL, 0.0, y));
            })
            .0,
        );
    }
    let p95 = summary("scroll step (two rows)", ms);
    let mut pages = Vec::new();
    for _ in 0..SAMPLES / 2 {
        y += VIEWPORT.1;
        pages.push(
            timed(&mut rt, |rt| {
                rt.update(move |_, tx| tx.scroll_to_instant(SCROLL, 0.0, y));
            })
            .0,
        );
    }
    summary("scroll step (a page)", pages);
    let (x, wy) = (VIEWPORT.0 / 2.0, VIEWPORT.1 / 2.0);
    let mut wheel = Vec::new();
    for _ in 0..SAMPLES {
        wheel.push(timed(&mut rt, |rt| rt.wheel(x, wy, -step)).0);
    }
    summary("wheel frame", wheel);
    assert!(p95 < BUDGET_MS, "scroll p95 {p95}ms");
}

fn one_field(s: &TextEdit, _: &mut Cx<TextEdit>) -> El {
    let t = tokens();
    let style = TextRole::Body.style(t, SizeClass::Regular);
    col()
        .key(SCROLL)
        .w_full()
        .grow(1.0)
        .scroll(crate::theme::rune::ScrollSpec {
            stick_bottom: false,
        })
        .child(
            text_input(s, style)
                .key(FIELD)
                .w_full()
                .on_edit(|s: &mut TextEdit| s),
        )
}

#[test]
#[ignore = "a timing run: --profile tour --ignored --nocapture"]
fn the_whole_document_in_one_rune_field_measured_for_comparison() {
    let doc = fifty_pages();
    let all: Vec<String> = doc
        .blocks()
        .iter()
        .map(super::model::EditBlock::plain)
        .collect();
    let mut edit = TextEdit::new(all.join("\n"));
    edit.set_caret(edit.text.len() / 2);
    let mut rt = Runtime::new(edit, one_field, VIEWPORT, Env::new(false, 2.0));
    rt.check_live_only(false);
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus(FIELD, false));
    for _ in 0..10 {
        rt.frame(DT);
    }
    let before = rt.state.text.len();
    let mut ms = Vec::new();
    for _ in 0..SAMPLES / 4 {
        let (took, committed) = timed(&mut rt, |rt| rt.key(Key::Text("a".into()).into()));
        assert!(committed);
        ms.push(took);
    }
    assert_eq!(rt.state.text.len(), before + SAMPLES / 4);
    report!(
        "one field: {} bytes, elements mounted: {}",
        before,
        rt.elements().len()
    );
    summary("one field keystroke (comparison)", ms);
}
