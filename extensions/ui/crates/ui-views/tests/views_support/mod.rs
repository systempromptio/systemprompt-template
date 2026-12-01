// Shared by the sign-in, settings, governance, notifications, Drive and
// Brain test binaries: the size matrix, a runtime over any host, and the
// fixture the library states example draws too. The lookups and the checks
// every state takes are ui-tour's probe.

#![allow(unused_imports, reason = "each test binary uses its own part")]

pub mod fixture;

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::frame::SizeClass;

pub use systemprompt_ui_tour::probe::{
    TOUCH, assert_focus_in_visual_order, assert_labelled, assert_still, assert_touch, find, has,
    keys_with, matrix, tokens,
};

pub const BRAND: Embedded = Embedded::Systemprompt;
pub const COMPACT: (f32, f32) = (390.0, 844.0);
pub const REGULAR: (f32, f32) = (1280.0, 800.0);
pub const WIDE: (f32, f32) = (1600.0, 1000.0);
pub const HZ: f64 = 120.0;
// Long enough for the slowest motion token any brand declares to land.
pub const SETTLE: f64 = 2.0;

pub fn sizes() -> [(SizeClass, (f32, f32)); 3] {
    [
        (SizeClass::Compact, COMPACT),
        (SizeClass::Regular, REGULAR),
        (SizeClass::Wide, WIDE),
    ]
}

pub fn run<S: 'static>(
    state: S,
    view: fn(&S, &mut Cx<S>) -> El,
    size: (f32, f32),
    dark: bool,
) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, size, Env::new(dark, 2.0));
    rt.frame(0.0);
    rt
}

pub fn settle<S: 'static>(rt: &mut Runtime<S>) {
    for _ in 0..(SETTLE * HZ) as usize {
        rt.frame(1.0 / HZ);
    }
}

pub fn focused<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused && !e.exiting)
        .and_then(|e| e.key)
}

pub fn press<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(0.0);
}

pub fn assert_state<S: 'static>(rt: &Runtime<S>, size: SizeClass) {
    assert_labelled(rt);
    assert_focus_in_visual_order(rt);
    if size.is_compact() {
        assert_touch(rt);
    }
}

pub fn scheme(dark: bool) -> &'static str {
    if dark { "dark" } else { "light" }
}

pub fn read<S: 'static, T>(rt: &mut Runtime<S>, f: impl FnOnce(&S) -> T) -> T {
    let mut out = None;
    rt.update(|s, _| out = Some(f(s)));
    let Some(value) = out else {
        panic!("the update did not run");
    };
    value
}
