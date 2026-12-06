//! What a state's frames showed while it was reached:
//!
//! `El::matched` handovers (a connected animation's, onto an element keyed
//! `session:...` or `instance:...`, apart from any other), siblings mounted
//! together that finished entering on different frames (an `enter_delay`
//! stagger, within Fluent's bound or past it), every timed entrance and exit
//! with whether its duration is one of the motion tokens (`timing`), the loops
//! still cycling on the last frame (the running indicator of section 4), and
//! the environment the view was drawn in (material, translucency, effects). A
//! settled capture shows none of the motion, so every frame the tour settles is
//! watched. The watch lives with the thread, since a cell runs start to capture
//! on one thread and the callers of `settle` and `press` pass no state of their
//! own.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use systemprompt_ui_components::drawer;
use systemprompt_ui_components::environment::{self, Environment};
use systemprompt_ui_components::theme::rune::Runtime;

mod once;
mod timing;

// Why: opacity this close to one is a finished entrance; an element styled
// fainter never counts, so it is never judged.
const ENTERED: f32 = 0.99;
// Why: a frame apart is rounding between siblings; two frames is a delay.
const STAGGER_FRAMES: usize = 2;
// Why: Fluent's list stagger is at most 8 rows 20 ms apart, 140 ms from the
// first to the last, which is 9 frames at the tour's 60 a second; the
// rounding allowance on top.
const STAGGER_LIMIT: usize = 9 + STAGGER_FRAMES;
// Why: the key prefixes a connected animation's elements carry: a
// session's title (ui-components `motion::connected`) and the gate's chosen
// instance (`motion::connected_instance`) and the launch's brand mark
// (`motion::connected_mark`).
const CONNECTED: [&str; 3] = [
    systemprompt_ui_components::motion::CONNECTED,
    systemprompt_ui_components::motion::INSTANCE,
    systemprompt_ui_components::motion::MARK,
];

fn lands_connected(key: &str) -> bool {
    CONNECTED.iter().any(|prefix| key.starts_with(prefix))
}

#[derive(Default)]
struct Watch {
    frame: usize,
    mounted: BTreeMap<String, (usize, String)>,
    entered: BTreeMap<String, usize>,
    last: BTreeMap<String, usize>,
    looped: BTreeSet<String>,
    revealed: BTreeSet<String>,
    on_drawer: BTreeSet<String>,
    matched: Vec<String>,
    connected: Vec<String>,
    phase: BTreeMap<String, f64>,
    cycled: BTreeMap<String, usize>,
    wrapped: BTreeSet<String>,
    fades: timing::Fades,
    reduced: bool,
    env: Environment,
}

struct Seen {
    path: String,
    key: Option<String>,
    parent: String,
    opacity: f32,
    looping: bool,
    phase: Option<f64>,
    exiting: bool,
    bound: bool,
}

thread_local! {
    static WATCH: RefCell<Watch> = RefCell::new(Watch::default());
}

/// What the frames since the cell started showed:
///
/// flights and staggers N1 forbids (`matched`, `staggered`), durations outside
/// the motion tokens (`off_token`), the motion it admits only when motion is
/// not reduced (`connected`, `staggers`, `timed`), the elements whose own loop
/// moved on the last frame, whether the cell ran under reduced motion, and the
/// environment of its last frame (`effects`, `translucent`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Witness {
    pub matched: Vec<String>,
    pub connected: Vec<String>,
    pub staggered: Vec<String>,
    pub staggers: Vec<String>,
    pub off_token: Vec<String>,
    pub timed: Vec<String>,
    pub looping: Vec<String>,
    pub reduced: bool,
    pub effects: bool,
    pub translucent: bool,
}

pub fn reset() {
    WATCH.with(|w| *w.borrow_mut() = Watch::default());
}

pub fn observe<S: 'static>(rt: &Runtime<S>) {
    let all = rt.elements();
    let handovers = rt.matched_handovers();
    let bound: Vec<bool> = (0..all.len())
        .map(|i| {
            std::iter::successors(Some(i), |&j| all[j].parent)
                .any(|j| all[j].hover > 0.0 || all[j].focused || all[j].item_selected)
        })
        .collect();
    let seen: Vec<Seen> = all
        .iter()
        .enumerate()
        .map(|(i, e)| Seen {
            path: e.path.clone(),
            key: e.key.clone(),
            parent: e.parent.map(|p| all[p].path.clone()).unwrap_or_default(),
            opacity: e.opacity,
            looping: std::iter::successors(Some(i), |&j| all[j].parent)
                .any(|j| all[j].loop_phase.is_some()),
            phase: e.loop_phase,
            exiting: e.exiting,
            bound: bound[i],
        })
        .collect();
    let reduced = rt.system_reduced_motion();
    let env = environment::get();
    WATCH.with(|w| {
        let mut w = w.borrow_mut();
        w.reduced = reduced;
        w.env = env;
        for h in handovers {
            let flight = format!("{} to {}", h.from, h.to);
            let onto = seen.iter().find(|e| e.path == h.to && !e.exiting);
            let connected = onto
                .and_then(|e| e.key.as_deref())
                .is_some_and(lands_connected);
            let list = if connected {
                &mut w.connected
            } else {
                &mut w.matched
            };
            if !list.contains(&flight) {
                list.push(flight);
            }
        }
        record(&mut w, &seen);
    });
}

fn record(w: &mut Watch, seen: &[Seen]) {
    w.frame += 1;
    let frame = w.frame;
    // Why: a drawer's panel, what it holds (which lands at once inside it, so
    // its opacity is the panel's) and the drawer's own scrim (its level
    // follows the panel's open fraction) all move with the drawer.
    let drawers: Vec<&str> = seen
        .iter()
        .filter_map(|e| e.key.as_deref()?.strip_suffix(drawer::PANEL))
        .collect();
    for e in seen {
        let own = e.key.as_deref().is_some_and(|k| {
            k.strip_suffix(drawer::PANEL)
                .or_else(|| k.strip_suffix(drawer::SCRIM))
                .is_some_and(|prefix| drawers.contains(&prefix))
        });
        if own || w.on_drawer.contains(&e.parent) {
            w.on_drawer.insert(e.path.clone());
        }
    }
    for e in seen.iter().filter(|e| e.exiting) {
        if !e.looping {
            w.fades.leaving(&e.path, frame);
        }
    }
    for e in seen.iter().filter(|e| !e.exiting) {
        // Why: a loop's opacity (the running indicator's pulse, which
        // 05-native-feel section 4 allows) rises and falls on its own
        // period; when it first reaches full says nothing of an entrance.
        if e.looping {
            w.looped.insert(e.path.clone());
        }
        // Why: a loop at rest (reduced motion, or a settled spring) keeps a
        // phase that stays put; only a phase that moves is a loop a
        // person sees running.
        if let Some(p) = e.phase {
            let was = w.phase.insert(e.path.clone(), p);
            if was.is_some_and(|was| (was - p).abs() > f64::EPSILON) {
                w.cycled.insert(e.path.clone(), frame);
            }
            if was.is_some_and(|was| p < was) {
                w.wrapped.insert(e.path.clone());
            }
        }
        // Why: a path missing from the frame before (gone, or leaving) that
        // shows again is a new mount; its first life's frame would pair it
        // with siblings it never entered beside.
        let back = w.last.insert(e.path.clone(), frame);
        if back.is_none_or(|was| was + 1 != frame) {
            w.mounted.insert(e.path.clone(), (frame, e.parent.clone()));
            w.entered.remove(&e.path);
            w.revealed.remove(&e.path);
            w.fades.mounted(&e.path);
        }
        if e.opacity >= ENTERED && !w.entered.contains_key(&e.path) {
            w.entered.insert(e.path.clone(), frame);
            // Why: a control shown only while the pointer or focus is on
            // its row, or the row is selected (a close on hover), was
            // mounted with its siblings and shows on a later frame because
            // of that state, not because it entered late; it is not a
            // stagger.
            let mount = w.mounted.get(&e.path).map(|(at, _)| *at);
            if e.bound && mount.is_some_and(|at| at < frame) {
                w.revealed.insert(e.path.clone());
            }
        }
        if !e.looping {
            w.fades.opacity(&e.path, e.opacity, frame);
        }
    }
}

// Why: every sibling group that entered apart, with how many frames lay
// between its first and its last.
fn spreads(w: &Watch) -> Vec<(String, usize)> {
    let mut groups: BTreeMap<(&str, usize), Vec<usize>> = BTreeMap::new();
    for (path, (mount, parent)) in &w.mounted {
        if w.looped.contains(path) || w.revealed.contains(path) {
            continue;
        }
        if let Some(&entered) = w.entered.get(path) {
            groups.entry((parent, *mount)).or_default().push(entered);
        }
    }
    groups
        .into_iter()
        .filter_map(|((parent, _), entered)| {
            let first = entered.iter().min()?;
            let last = entered.iter().max()?;
            (last - first >= STAGGER_FRAMES).then(|| {
                (
                    format!(
                        "the children of {parent:?} enter over {} frames",
                        last - first
                    ),
                    last - first,
                )
            })
        })
        .collect()
}

fn staggered(w: &Watch) -> Vec<String> {
    spreads(w)
        .into_iter()
        .filter(|(_, n)| *n > STAGGER_LIMIT)
        .map(|(what, _)| what)
        .collect()
}

fn staggers(w: &Watch) -> Vec<String> {
    spreads(w)
        .into_iter()
        .filter(|(_, n)| *n <= STAGGER_LIMIT)
        .map(|(what, _)| what)
        .collect()
}

fn looping(w: &Watch) -> Vec<String> {
    w.cycled
        .iter()
        .filter(|&(_, &at)| at == w.frame)
        .filter(|&(path, _)| !once::played_out(w, path))
        .map(|(path, _)| path.clone())
        .collect()
}

pub fn one_shot_running() -> bool {
    WATCH.with(|w| once::under_way(&w.borrow()))
}

pub fn take() -> Witness {
    WATCH.with(|w| {
        let w = w.borrow();
        let tokens = timing::tokens();
        let timed = w.fades.timed(&w.looped);
        Witness {
            matched: w.matched.clone(),
            connected: w.connected.clone(),
            staggered: staggered(&w),
            staggers: staggers(&w),
            off_token: timing::off_token(&timed, &tokens, &w.on_drawer, timing::drawer_spring()),
            timed: timed
                .iter()
                .filter(|t| !timing::held(t, &w.on_drawer, timing::drawer_spring()))
                .map(timing::describe)
                .collect(),
            looping: looping(&w),
            reduced: w.reduced,
            effects: w.env.effects,
            translucent: w.env.translucent,
        }
    })
}

#[cfg(test)]
mod tests;
