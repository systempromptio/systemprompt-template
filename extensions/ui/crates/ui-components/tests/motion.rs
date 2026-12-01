//! Motion tests for the components: each transition is recorded frame by
//! frame on Rune's virtual clock by `rune::motion_gate`, which fails on a
//! pop, a jump, a flicker, a cut exit or motion that never settles. Beside
//! the gate, assertions read the presented rects to check that an overlay
//! reversed halfway travels back from where it was, that exits play to the
//! end, and that reduced motion fades without travel.

mod motion {
    pub mod drawer;
    pub mod enable;
    pub mod finger;
    pub mod grammar;
    pub mod overlays;
    pub mod press;
    pub mod reduced;
    pub mod reflow;
}

use systemprompt_ui_components::theme::rune::motion_gate::{Recording, Run};
use systemprompt_ui_components::theme::rune::{Cx, El, ElementInfo, Env, Key, KeyEvent, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

pub const SIZE: (f32, f32) = (720.0, 540.0);
pub const HZ: f64 = 60.0;
pub const STEP: f64 = 1.0 / HZ;

pub fn tokens<S: 'static>(cx: &Cx<S>) -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(cx.system_dark())
}

pub fn runtime<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, SIZE, Env::new(false, 2.0));
    rt.frame(0.0);
    rt
}

// A recorded run: settled first, then `script` drives it.
pub fn record<S: 'static>(
    state: S,
    view: fn(&S, &mut Cx<S>) -> El,
    script: impl FnOnce(&mut Run<S>),
) -> Recording {
    let mut r = Run::new(Runtime::new(state, view, SIZE, Env::new(false, 2.0)), HZ);
    r.idle(1.0);
    r.step();
    script(&mut r);
    r.rec
}

pub fn press_key<S: 'static>(rt: &mut Runtime<S>, k: Key) {
    rt.key(KeyEvent::from(k));
}

// The element keyed `key`, exiting or not.
pub fn info<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
}

pub fn tap<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("{key} is not laid out"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
}

// Frames `n` steps and returns the element's presented rect and opacity
// on each (none once it has gone).
pub fn track<S: 'static>(rt: &mut Runtime<S>, key: &str, n: usize) -> Vec<Option<([f32; 4], f32)>> {
    (0..n)
        .map(|_| {
            rt.frame(STEP);
            info(rt, key).map(|e| (e.rect, e.opacity))
        })
        .collect()
}

// The largest move of any edge between two frames.
pub fn edge_step(a: [f32; 4], b: [f32; 4]) -> f32 {
    let edges = |r: [f32; 4]| [r[0], r[1], r[0] + r[2], r[1] + r[3]];
    edges(a)
        .iter()
        .zip(edges(b))
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f32::max)
}
