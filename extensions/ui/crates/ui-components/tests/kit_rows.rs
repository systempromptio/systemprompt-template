//! Headless tests for the pressable data table rows and the list row at a
//! phone's width: each view is built in Rune's in-process runtime at 320pt,
//! and the assertions read the element list (bounds, fills, focus) and the
//! state the press handlers change, never pixels.
#![cfg(test)]

#[path = "kit_rows/action_row.rs"]
mod action_row;
#[path = "kit_rows/list_row.rs"]
mod list_row;
#[path = "kit_rows/table.rs"]
mod table;

use systemprompt_ui_components::theme::rune::{Cx, El, ElementInfo, Env, Key, KeyEvent, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};
pub use systemprompt_ui_tour::probe::scheme_tokens;

pub const NARROW: (f32, f32) = (320.0, 480.0);
const STEP: f64 = 1.0 / 60.0;
const SETTLE: usize = 60;
const SLACK: f32 = 0.5;

pub fn runtime<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, NARROW, Env::new(false, 2.0));
    rt.set_tab_visits_controls(true);
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

pub fn scheme_tokens_static() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

pub fn settle<S: 'static>(rt: &mut Runtime<S>) {
    for _ in 0..SETTLE {
        rt.frame(STEP);
    }
}

pub fn key<S: 'static>(rt: &mut Runtime<S>, k: Key) {
    rt.key(KeyEvent::from(k));
    settle(rt);
}

pub fn click<S: 'static>(rt: &mut Runtime<S>, target: &str) {
    let (x, y) = rt
        .find(target)
        .unwrap_or_else(|| panic!("{target} is not laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

pub fn hover<S: 'static>(rt: &mut Runtime<S>, target: &str) {
    let (x, y) = rt
        .find(target)
        .unwrap_or_else(|| panic!("{target} is not laid out"));
    rt.pointer_move(x, y);
    settle(rt);
}

pub fn element<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
}

pub fn focused<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key)
}

// Why: the narrow-width rule: no element under `container` reaches past
// its trailing edge, so nothing is pushed out of the row.
pub fn inside<S: 'static>(rt: &Runtime<S>, container: &str, keys: &[&str]) {
    let box_ = element(rt, container).rect;
    let edge = box_[0] + box_[2];
    for k in keys {
        let r = element(rt, k).rect;
        let end = r[0] + r[2];
        assert!(
            end <= edge + SLACK,
            "{k} ends at {end} past {container}'s edge {edge}"
        );
        assert!(r[2] <= box_[2] + SLACK, "{k} is wider than {container}");
    }
}
