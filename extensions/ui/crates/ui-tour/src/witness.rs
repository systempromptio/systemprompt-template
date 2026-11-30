//! What a state's frames showed while it was reached: `El::matched`
//! handovers, siblings mounted together that finished entering on
//! different frames (an `enter_delay` stagger), and the loops still
//! cycling on the last frame (the running indicator of section 4). A settled
//! capture shows neither, so every frame the tour settles is watched. The watch
//! lives with the thread, since a cell runs start to capture on one thread and
//! the callers of `settle` and `press` pass no state of their own.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use systemprompt_ui_components::theme::rune::Runtime;

// Why: opacity this close to one is a finished entrance; an element styled
// fainter never counts, so it is never judged.
const ENTERED: f32 = 0.99;
// Why: a frame apart is rounding between siblings; two frames is a delay.
const STAGGER_FRAMES: usize = 2;

#[derive(Default)]
struct Watch {
    frame: usize,
    mounted: BTreeMap<String, (usize, String)>,
    entered: BTreeMap<String, usize>,
    last: BTreeMap<String, usize>,
    looped: BTreeSet<String>,
    matched: Vec<String>,
    phase: BTreeMap<String, f64>,
    cycled: BTreeMap<String, usize>,
    reduced: bool,
}

/// One element as a frame showed it: its path, its parent's, its effective
/// opacity, whether a loop (its own or an ancestor's) drives it, and its
/// own loop's phase.
struct Seen {
    path: String,
    parent: String,
    opacity: f32,
    looping: bool,
    phase: Option<f64>,
}

thread_local! {
    static WATCH: RefCell<Watch> = RefCell::new(Watch::default());
}

/// What the frames since the cell started showed that N1 forbids, the
/// elements whose own loop moved on the last frame, and whether the cell
/// ran under reduced motion.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Witness {
    pub matched: Vec<String>,
    pub staggered: Vec<String>,
    pub looping: Vec<String>,
    pub reduced: bool,
}

pub fn reset() {
    WATCH.with(|w| *w.borrow_mut() = Watch::default());
}

pub fn observe<S: 'static>(rt: &Runtime<S>) {
    let all = rt.elements();
    let handovers = rt.matched_handovers();
    let seen: Vec<Seen> = all
        .iter()
        .enumerate()
        .filter(|(_, e)| !e.exiting)
        .map(|(i, e)| Seen {
            path: e.path.clone(),
            parent: e.parent.map(|p| all[p].path.clone()).unwrap_or_default(),
            opacity: e.opacity,
            looping: std::iter::successors(Some(i), |&j| all[j].parent)
                .any(|j| all[j].loop_phase.is_some()),
            phase: e.loop_phase,
        })
        .collect();
    let reduced = rt.system_reduced_motion();
    WATCH.with(|w| {
        let mut w = w.borrow_mut();
        w.reduced = reduced;
        for h in handovers {
            let flight = format!("{} to {}", h.from, h.to);
            if !w.matched.contains(&flight) {
                w.matched.push(flight);
            }
        }
        record(&mut w, &seen);
    });
}

fn record(w: &mut Watch, seen: &[Seen]) {
    w.frame += 1;
    let frame = w.frame;
    for e in seen {
        // Why: a loop's opacity (the running indicator's pulse, which
        // 05-native-feel section 4 allows) rises and falls on its own
        // period; when it first reaches full says nothing of an entrance.
        if e.looping {
            w.looped.insert(e.path.clone());
        }
        // Why: a loop at rest (reduced motion, or a settled spring) keeps a
        // phase that no longer changes; only a phase that moves is a loop a
        // person sees running.
        if let Some(p) = e.phase {
            let was = w.phase.insert(e.path.clone(), p);
            if was.is_some_and(|was| (was - p).abs() > f64::EPSILON) {
                w.cycled.insert(e.path.clone(), frame);
            }
        }
        // Why: a path missing from the frame before (gone, or leaving) that
        // shows again is a new mount; its first life's frame would pair it
        // with siblings it never entered beside.
        let back = w.last.insert(e.path.clone(), frame);
        if back.is_none_or(|was| was + 1 != frame) {
            w.mounted.insert(e.path.clone(), (frame, e.parent.clone()));
            w.entered.remove(&e.path);
        }
        if e.opacity >= ENTERED {
            w.entered.entry(e.path.clone()).or_insert(frame);
        }
    }
}

fn staggered(w: &Watch) -> Vec<String> {
    let mut groups: BTreeMap<(&str, usize), Vec<usize>> = BTreeMap::new();
    for (path, (mount, parent)) in &w.mounted {
        if w.looped.contains(path) {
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
                format!(
                    "the children of {parent:?} enter over {} frames",
                    last - first
                )
            })
        })
        .collect()
}

fn looping(w: &Watch) -> Vec<String> {
    w.cycled
        .iter()
        .filter(|&(_, &at)| at == w.frame)
        .map(|(path, _)| path.clone())
        .collect()
}

pub fn take() -> Witness {
    WATCH.with(|w| {
        let w = w.borrow();
        Witness {
            matched: w.matched.clone(),
            staggered: staggered(&w),
            looping: looping(&w),
            reduced: w.reduced,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(path: &str, opacity: f32, looping: bool) -> Seen {
        Seen {
            path: format!("row/{path}"),
            parent: "row".to_owned(),
            opacity,
            looping,
            phase: None,
        }
    }

    fn phased(path: &str, phase: Option<f64>) -> Seen {
        Seen {
            phase,
            ..seen(path, 1.0, phase.is_some())
        }
    }

    fn loops(frames: &[Vec<Seen>]) -> Vec<String> {
        let mut w = Watch::default();
        for frame in frames {
            record(&mut w, frame);
        }
        looping(&w)
    }

    #[test]
    fn a_phase_that_moves_on_the_last_frame_is_a_running_loop() {
        let frames: Vec<Vec<Seen>> = (0..10u8)
            .map(|i| {
                vec![
                    phased("title", None),
                    phased("dot", Some(f64::from(i) / 10.0)),
                ]
            })
            .collect();
        assert_eq!(loops(&frames), vec!["row/dot".to_owned()]);
    }

    #[test]
    fn a_loop_at_rest_or_gone_is_not_running() {
        let rest: Vec<Vec<Seen>> = (0..10).map(|_| vec![phased("dot", Some(1.0))]).collect();
        assert!(loops(&rest).is_empty());
        let mut ended: Vec<Vec<Seen>> = (0..5u8)
            .map(|i| vec![phased("dot", Some(f64::from(i) / 10.0))])
            .collect();
        ended.extend((0..5).map(|_| vec![phased("title", None)]));
        assert!(loops(&ended).is_empty());
    }

    fn run(frames: &[Vec<Seen>]) -> Vec<String> {
        let mut w = Watch::default();
        for frame in frames {
            record(&mut w, frame);
        }
        staggered(&w)
    }

    #[test]
    fn siblings_that_finish_entering_apart_are_a_stagger() {
        let frames: Vec<Vec<Seen>> = (0..10u8)
            .map(|i| {
                vec![
                    seen("title", 1.0, false),
                    seen("meta", f32::from(i) / 9.0, false),
                ]
            })
            .collect();
        assert_eq!(run(&frames).len(), 1);
    }

    #[test]
    fn a_pulse_beside_still_siblings_is_not_a_stagger() {
        let frames: Vec<Vec<Seen>> = (0..60u8)
            .map(|i| {
                let pulse = 0.4 + 0.6 * (f32::from(i) / 59.0);
                vec![seen("title", 1.0, false), seen("running", pulse, true)]
            })
            .collect();
        assert!(run(&frames).is_empty());
    }

    #[test]
    fn a_path_that_once_looped_stays_out_when_its_mark_changes() {
        let mut frames: Vec<Vec<Seen>> = (0..5)
            .map(|_| vec![seen("subject", 1.0, false), seen("state", 0.4, true)])
            .collect();
        frames.extend((0..5).map(|_| vec![seen("subject", 1.0, false), seen("state", 1.0, false)]));
        assert!(run(&frames).is_empty());
    }

    #[test]
    fn a_remount_is_judged_with_what_mounted_beside_it() {
        let mut frames = vec![
            vec![seen("page", 1.0, false), seen("panel", 0.2, false)],
            vec![seen("page", 1.0, false)],
        ];
        frames.extend((0..5).map(|_| vec![seen("page", 1.0, false), seen("panel", 1.0, false)]));
        assert!(run(&frames).is_empty());
    }
}
