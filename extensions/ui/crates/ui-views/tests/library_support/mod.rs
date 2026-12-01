// Shared by the Drive and Brain test binaries: the size matrix, element
// lookups and the checks every state takes (labels, focus in reading order,
// touch targets, nothing moving on the first frame), and the fixture the
// states example draws too.

pub mod fixture;

use systemprompt_ui_views::components::theme::rune::{
    Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime,
};
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_views::frame::SizeClass;


pub const BRAND: Embedded = Embedded::Systemprompt;
pub const COMPACT: (f32, f32) = (390.0, 844.0);
pub const REGULAR: (f32, f32) = (1280.0, 800.0);
pub const WIDE: (f32, f32) = (1600.0, 1000.0);
pub const TOUCH: f32 = 44.0;
pub const HZ: f64 = 120.0;
// Long enough for the slowest motion token any brand declares to land.
pub const SETTLE: f64 = 2.0;

pub fn tokens(brand: Embedded, dark: bool) -> &'static Tokens {
    UiTheme::embedded(brand).tokens(dark)
}

// Every brand in light and dark.
pub fn matrix() -> impl Iterator<Item = (Embedded, bool)> {
    Embedded::ALL
        .into_iter()
        .flat_map(|brand| [(brand, false), (brand, true)])
}

// Every size class with the window it is drawn at.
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

pub fn keys_with<S: 'static>(rt: &Runtime<S>, prefix: &str) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key)
        .filter(|k| k.starts_with(prefix))
        .collect()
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

// Every focusable element has a role and a label.
pub fn assert_labelled<S: 'static>(rt: &Runtime<S>) {
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
    {
        assert!(!e.role.is_empty(), "{:?} has no role", e.key);
        assert!(
            e.label.as_deref().is_some_and(|l| !l.is_empty()),
            "{:?} has no label",
            e.key
        );
    }
}

// Focus order is reading order: top to bottom, leading to trailing, and
// column by column.
pub fn assert_focus_in_visual_order<S: 'static>(rt: &Runtime<S>) {
    let stops: Vec<ElementInfo> = rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting && e.rect[2] > 0.0)
        .collect();
    for pair in stops.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let same_line = (a.rect[1] - b.rect[1]).abs() < a.rect[3].min(b.rect[3]) / 2.0;
        // A stop wholly to the right of the last starts the next column, as
        // a page's content follows its section list.
        let next_column = b.rect[0] >= a.rect[0] + a.rect[2];
        let in_order = if same_line {
            a.rect[0] <= b.rect[0]
        } else {
            next_column || a.rect[1] < b.rect[1]
        };
        assert!(
            in_order,
            "focus goes from {:?} to {:?} against the reading order",
            a.key, b.key
        );
    }
}

// At Compact every focusable control is at least 44 pt tall.
pub fn assert_touch<S: 'static>(rt: &Runtime<S>) {
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
    {
        // Headings take focus on a push to announce the page; they are not
        // touch targets.
        if e.role == "textbox" || e.role == "heading" || e.rect[3] == 0.0 {
            continue;
        }
        assert!(
            e.rect[3] + 0.5 >= TOUCH,
            "{:?} ({}) is {} tall",
            e.key,
            e.role,
            e.rect[3]
        );
    }
}

// Nothing animates on the first frame, loops aside.
pub fn assert_still<S: 'static>(rt: &Runtime<S>) {
    let moving: Vec<_> = rt
        .elements()
        .into_iter()
        // The kit skeleton's sheen sweeps from the start by design.
        .filter(|e| {
            e.moving && e.loop_phase.is_none() && !e.path.contains("/sheen")
            // The ambient wash of the splash and the empty session drifts
            // by design (05-native-feel section 4).
            && !e.path.contains("ambient-wash")
        })
        .map(|e| e.path)
        .collect();
    assert!(moving.is_empty(), "moving on the first frame: {moving:?}");
}

// The checks every state takes at its size.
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

// What the host holds now, read through an update.
pub fn read<S: 'static, T>(rt: &mut Runtime<S>, f: impl FnOnce(&S) -> T) -> T {
    let mut out = None;
    rt.update(|s, _| out = Some(f(s)));
    let Some(value) = out else {
        panic!("the update did not run");
    };
    value
}
