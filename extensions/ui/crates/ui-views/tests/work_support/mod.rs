// Shared by the working pane and the proposal review test binaries: the
// brand matrix, a runtime over any host, element lookups, a pointer press
// and the checks every state takes (labels, focus in reading order).

use systemprompt_ui_views::components::theme::rune::{Cx, El, ElementInfo, Env, Runtime};
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme};

pub const BRAND: Embedded = Embedded::Systemprompt;
pub const PANE: (f32, f32) = (480.0, 800.0);

pub fn tokens(brand: Embedded, dark: bool) -> &'static Tokens {
    UiTheme::embedded(brand).tokens(dark)
}

// Every brand in light and dark.
pub fn matrix() -> impl Iterator<Item = (Embedded, bool)> {
    Embedded::ALL
        .into_iter()
        .flat_map(|brand| [(brand, false), (brand, true)])
}

pub fn run<S: 'static>(host: S, view: fn(&S, &mut Cx<S>) -> El, dark: bool) -> Runtime<S> {
    let mut rt = Runtime::new(host, view, PANE, Env::new(dark, 2.0));
    rt.frame(0.0);
    rt
}

pub fn find<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

pub fn has<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

pub fn click<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let e = find(rt, key);
    let (x, y) = (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

// Every interactive element has a role and a label.
pub fn assert_labelled<S: 'static>(rt: &Runtime<S>) {
    for e in rt.elements().into_iter().filter(|e| e.focusable) {
        assert!(!e.role.is_empty(), "{:?} has no role", e.key);
        assert!(
            e.label.as_deref().is_some_and(|l| !l.is_empty()),
            "{:?} has no label",
            e.key
        );
    }
}

// The focusable elements' keys in focus order, which is tree order.
pub fn focus_order<S: 'static>(rt: &Runtime<S>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
        .filter_map(|e| e.key)
        .collect()
}

// Every focusable element in tree order is also in reading order: top to
// bottom, then leading to trailing within a line.
pub fn assert_focus_in_visual_order<S: 'static>(rt: &Runtime<S>) {
    let stops: Vec<ElementInfo> = rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
        .collect();
    for pair in stops.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let same_line = (a.rect[1] - b.rect[1]).abs() < a.rect[3].min(b.rect[3]) / 2.0;
        let in_order = if same_line {
            a.rect[0] <= b.rect[0]
        } else {
            a.rect[1] < b.rect[1]
        };
        assert!(
            in_order,
            "focus goes from {:?} to {:?} against the reading order",
            a.key, b.key
        );
    }
}
