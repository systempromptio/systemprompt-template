//! What a state's frames showed while it was reached: `El::matched`
//! handovers, and siblings mounted together that finished entering on
//! different frames (an `enter_delay` stagger). A settled capture shows
//! neither, so every frame the tour settles is watched. The watch lives with
//! the thread, since a cell runs start to capture on one thread and the
//! callers of `settle` and `press` pass no state of their own.

use std::cell::RefCell;
use std::collections::BTreeMap;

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
    matched: Vec<String>,
}

thread_local! {
    static WATCH: RefCell<Watch> = RefCell::new(Watch::default());
}

/// What the frames since the cell started showed that N1 forbids.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Witness {
    pub matched: Vec<String>,
    pub staggered: Vec<String>,
}

pub fn reset() {
    WATCH.with(|w| *w.borrow_mut() = Watch::default());
}

pub fn observe<S: 'static>(rt: &Runtime<S>) {
    let all = rt.elements();
    let handovers = rt.matched_handovers();
    WATCH.with(|w| {
        let mut w = w.borrow_mut();
        w.frame += 1;
        let frame = w.frame;
        for h in handovers {
            let flight = format!("{} to {}", h.from, h.to);
            if !w.matched.contains(&flight) {
                w.matched.push(flight);
            }
        }
        for e in all.iter().filter(|e| !e.exiting) {
            let parent = e.parent.map(|p| all[p].path.clone()).unwrap_or_default();
            w.mounted.entry(e.path.clone()).or_insert((frame, parent));
            if e.opacity >= ENTERED {
                w.entered.entry(e.path.clone()).or_insert(frame);
            }
        }
    });
}

pub fn take() -> Witness {
    WATCH.with(|w| {
        let w = w.borrow();
        let mut groups: BTreeMap<(&str, usize), Vec<usize>> = BTreeMap::new();
        for (path, (mount, parent)) in &w.mounted {
            if let Some(&entered) = w.entered.get(path) {
                groups.entry((parent, *mount)).or_default().push(entered);
            }
        }
        let staggered = groups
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
            .collect();
        Witness {
            matched: w.matched.clone(),
            staggered,
        }
    })
}
