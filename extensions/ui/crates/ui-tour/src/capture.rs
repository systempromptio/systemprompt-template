//! Driving a subject in Rune's in-process runtime and capturing what a reader
//! finds:
//!
//! the accessibility tree with the busy flags, the keyed elements and where
//! they are drawn, the Tab order and where focus is, with every drawn element
//! and what the frames that reached the state showed, for the native rules.
//!
//! No GPU is needed.

use std::collections::{BTreeMap, BTreeSet};

// JSON: the accessibility tree is the toolkit's own JSON dump.
use serde_json::Value;
use systemprompt_ui_components::environment::{self, Environment};
use systemprompt_ui_components::theme::rune::{
    Color, Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime,
};
use systemprompt_ui_components::theme::{Embedded, UiTheme, current};

use crate::cell::{Cell, Motion};
use crate::drawn::{Drawn, drawn};
use crate::layout::{Geometry, is_status_mark};
use crate::witness::{self, Witness};

const STEP: f64 = 1.0 / 60.0;
const SETTLE_FRAMES: usize = 90;
// Why: the frames a one-shot still playing when the settle budget runs out
// may take to reach its end (four seconds; the splash's mark build ends at
// 1.56 s); a loop that repeats wraps and gets none of them.
const ONE_SHOT_FRAMES: usize = 240;
const MAX_STOPS: usize = 16;

/// A screen or story drawn from its state alone.
pub type View<S> = fn(&S, &mut Cx<S>) -> El;

/// What one subject looks like to a reader in one cell.
///
/// `focus` is the Tab order walked after the capture and `stops` the keyed
/// chain of each stop; `cycled` is true when the walk came back to a stop it
/// had visited. `focused` is where focus was before the walk, and `history`
/// where it was after each step of the subject's script. `drawn` is every
/// element, keyed or not, and `witness` what the frames that reached the state
/// showed.
#[derive(Debug)]
pub struct Capture {
    pub tree: Value,
    pub busy: BTreeSet<String>,
    pub elements: BTreeMap<String, Value>,
    pub geometry: Vec<Geometry>,
    pub viewport: (f32, f32),
    pub focus: Vec<String>,
    pub stops: Vec<Vec<String>>,
    pub cycled: bool,
    pub focused: Option<String>,
    pub history: Vec<Option<String>>,
    pub drawn: Vec<Drawn>,
    pub witness: Witness,
}

// Why: once a frame leaves nothing moving and no wake asked for, a later
// frame shows nothing new, so the walk stops after one such frame more (the
// frame that brought motion to rest still moved, and the witness reads the
// last frame for loops still running); motion that never rests (a loop)
// still runs the whole budget. Running the budget
// every time made a capture cost about 1500 debug frames and the desktop
// tour's sweeps hours. A one-shot (a sequence that plays once and rests)
// still playing at the budget is finite, not motion that never rests, so the
// walk runs on until it ends, within its own bound, and only for it.
pub fn settle<S: 'static>(rt: &mut Runtime<S>) {
    let mut was_quiet = false;
    for frame in 0..SETTLE_FRAMES + ONE_SHOT_FRAMES {
        if frame >= SETTLE_FRAMES && !witness::one_shot_running() {
            break;
        }
        let moving = rt.frame(STEP);
        witness::observe(rt);
        let quiet = !moving && rt.wake_deadline().is_none();
        if quiet && was_quiet {
            break;
        }
        was_quiet = quiet;
    }
}

pub fn press<S: 'static>(rt: &mut Runtime<S>, event: KeyEvent) {
    rt.key(event);
    settle(rt);
}

pub fn tab<S: 'static>(rt: &mut Runtime<S>) {
    press(
        rt,
        KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        },
    );
}

pub fn start<S: 'static>(state: S, view: View<S>, cell: Cell, viewport: (f32, f32)) -> Runtime<S> {
    witness::reset();
    let mut rt = Runtime::new(state, view, viewport, Env::new(cell.dark, 2.0));
    // Why: a bare runtime knows only Rune's built-in face, so the brand's
    // embedded files and the theme's family slots are registered as the
    // installed host registers them, or every face falls back.
    let theme = current();
    for face in theme.fonts() {
        rt.add_font(*face);
    }
    let (sans, mono) = theme.families();
    rt.set_font_families(sans, mono);
    rt.set_tab_visits_controls(true);
    rt.set_system_reduced_motion(cell.motion == Motion::Reduced);
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

// Why: the environment column (`cell::ENVIRONMENTS`): a run that sets
// none draws in the headless default, opaque and still, which stands for
// the CPU renderer and reduced transparency; a column that asks for the
// material and the signature moments sets it before the first frame, as
// the host sets it before its view.
pub fn start_with<S: 'static>(
    state: S,
    view: View<S>,
    cell: Cell,
    viewport: (f32, f32),
    env: Environment,
) -> Runtime<S> {
    environment::set(env);
    start(state, view, cell, viewport)
}

fn chain(all: &[ElementInfo], mut at: Option<usize>) -> Vec<String> {
    let mut keys = Vec::new();
    while let Some(i) = at {
        if let Some(k) = &all[i].key {
            keys.push(k.clone());
        }
        at = all[i].parent;
    }
    keys.reverse();
    keys
}

// Why: focus often lands on an inner part with no key (a field's editor), so
// a stop is named by the nearest keyed element that holds it, with that
// element's keyed chain.
fn holder(all: &[ElementInfo]) -> Option<(String, Vec<String>)> {
    let at = all.iter().find(|e| e.focused && !e.exiting)?;
    let within = |p: &str| at.path == p || at.path.starts_with(&format!("{p}/"));
    let keyed = all
        .iter()
        .enumerate()
        .filter(|(_, e)| e.key.is_some() && !e.exiting && within(&e.path))
        .max_by_key(|(_, e)| e.path.len());
    Some(match keyed {
        Some((i, e)) => (e.key.clone().unwrap_or_default(), chain(all, Some(i))),
        None => (at.path.clone(), vec![at.path.clone()]),
    })
}

pub fn focused<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    holder(&rt.elements()).map(|(key, _)| key)
}

// Why: the accent fill of every embedded brand and the installed theme in
// both schemes, so the one_primary rule finds an accent-filled element
// whichever brand drew it.
fn accents() -> Vec<Color> {
    Embedded::ALL
        .into_iter()
        .map(UiTheme::embedded)
        .chain([current()])
        .flat_map(|t| [false, true].map(|dark| t.tokens(dark).kit.c.bg_accent))
        .collect()
}

// Why: a looping mark's ring scales past the status mark's size mid beat;
// it is judged by the size it is laid out at, before its loop's scale.
fn at_rest(element: &ElementInfo) -> [f32; 4] {
    let [left, top, width, height] = element.rect;
    let scale = if element.scale > 0.0 {
        element.scale
    } else {
        1.0
    };
    [left, top, width / scale, height / scale]
}

// Why: an element is named by its keyed ancestors as a tree node is, so a
// layout rule can pick out a key Rune repeats.
fn geometry(all: &[ElementInfo]) -> Vec<Geometry> {
    let accents = accents();
    all.iter()
        .enumerate()
        .filter(|(_, e)| !e.exiting && e.key.is_some())
        .map(|(i, e)| Geometry {
            chain: chain(all, Some(i)),
            rect: e.rect,
            visible: e.visible,
            text_size: e.text_style.as_ref().map(|s| s.size),
            text_cut: e.text_cut,
            scrolls_x: e.scroll_axes[0],
            accent: e.opacity > 0.0
                && accents.contains(&e.fill)
                && !is_status_mark(at_rest(e), e.radius),
        })
        .collect()
}

fn elements(all: Vec<ElementInfo>) -> BTreeMap<String, Value> {
    all.into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| {
            let key = e.key?;
            let mut node = serde_json::Map::new();
            node.insert("key".to_owned(), Value::from(key.clone()));
            node.insert("role".to_owned(), Value::from(e.role));
            if let Some(label) = e.label {
                node.insert("name".to_owned(), Value::from(label));
            }
            Some((key, Value::Object(node)))
        })
        .collect()
}

// Why: the Tab walk moves focus, so the tree and focus are read first.
pub fn capture<S: 'static>(
    rt: &mut Runtime<S>,
    viewport: (f32, f32),
    history: Vec<Option<String>>,
) -> Capture {
    let tree = rt.accessibility_json();
    let busy = rt
        .accessibility_tree()
        .nodes
        .iter()
        .filter(|(_, n)| n.is_busy())
        .filter_map(|(_, n)| n.author_id().map(str::to_owned))
        .collect();
    let witness = witness::take();
    let all = rt.elements();
    let focused = holder(&all).map(|(key, _)| key);
    let geometry = geometry(&all);
    let drawn = drawn(&all);
    let elements = elements(all);
    let (mut focus, mut stops, mut cycled) = (Vec::new(), Vec::new(), false);
    for _ in 0..MAX_STOPS {
        tab(rt);
        match holder(&rt.elements()) {
            Some((key, _)) if focus.contains(&key) => {
                cycled = true;
                break;
            },
            Some((key, keys)) => {
                focus.push(key);
                stops.push(keys);
            },
            None => break,
        }
    }
    Capture {
        tree,
        busy,
        elements,
        geometry,
        viewport,
        focus,
        stops,
        cycled,
        focused,
        history,
        drawn,
        witness,
    }
}
