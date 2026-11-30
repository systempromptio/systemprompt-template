//! What the audit reads of each frame: every keyed element's edges, opacity
//! and scale by its tree path, exiting elements included, since an exit is
//! motion too, with a scroll's offset added back so a scroll is not read as
//! motion. Beside the poses: which elements belong to an overlay (the only
//! ones that may fade), which run a loop (a spinner or a pulse), which reveal
//! text word by word, and the `El::matched` handovers of the frame.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_ui_components::theme::rune::{ElementInfo, Runtime};

/// Left, top, right and bottom edges in points, then opacity and scale.
pub type Pose = [f32; 6];

pub const OPACITY: usize = 4;
pub const SCALE: usize = 5;

/// One frame: each keyed element's pose, by path.
pub type Frame = BTreeMap<String, Pose>;

// Why: the surfaces section 4 lets fade: a menu, popover, picker, tooltip
// or dialog, or anything the kit paints above its siblings as a layer.
const OVERLAY_ROLES: &[&str] = &["dialog", "alertdialog", "menu", "tooltip"];

/// What one frame showed beside the poses.
#[derive(Debug, Clone, Default)]
pub struct Marks {
    pub overlay: BTreeSet<String>,
    pub looping: BTreeSet<String>,
    pub indicators: usize,
    pub revealing: Vec<String>,
    pub matched: Vec<String>,
}

fn above(all: &[ElementInfo], i: usize) -> impl Iterator<Item = &ElementInfo> {
    std::iter::successors(Some(i), move |&j| all[j].parent).map(move |j| &all[j])
}

pub fn frame<S: 'static>(rt: &Runtime<S>) -> (Frame, Marks) {
    let all = rt.elements();
    let mut marks = Marks::default();
    let mut poses = Frame::new();
    for (i, e) in all.iter().enumerate() {
        let overlay = above(&all, i).any(|a| a.raised || OVERLAY_ROLES.contains(&a.role));
        let looping = above(&all, i).any(|a| a.loop_phase.is_some());
        let outer_loop =
            e.loop_phase.is_some() && above(&all, i).skip(1).all(|a| a.loop_phase.is_none());
        marks.indicators += usize::from(outer_loop && !e.exiting);
        if e.revealing {
            marks.revealing.push(e.path.clone());
        }
        if e.key.is_none() {
            continue;
        }
        if overlay {
            marks.overlay.insert(e.path.clone());
        }
        if looping {
            marks.looping.insert(e.path.clone());
        }
        let [x, y, w, h] = e.rect;
        let (x, y) = (x + e.scrolled[0], y + e.scrolled[1]);
        poses.insert(e.path.clone(), [x, y, x + w, y + h, e.opacity, e.scale]);
    }
    marks.matched = rt
        .matched_handovers()
        .into_iter()
        .map(|h| format!("{} to {}", h.from, h.to))
        .collect();
    (poses, marks)
}

/// The frames of a run, with the frames an act landed on.
#[derive(Default)]
pub struct Film {
    pub frames: Vec<Frame>,
    pub marks: Vec<Marks>,
    pub acts: Vec<(usize, &'static str)>,
}

impl Film {
    pub fn push<S: 'static>(&mut self, rt: &Runtime<S>) {
        let (poses, marks) = frame(rt);
        self.frames.push(poses);
        self.marks.push(marks);
    }

    // Why: the frame an act lands on is the next one pushed.
    pub fn mark(&mut self, label: &'static str) {
        self.acts.push((self.frames.len(), label));
    }

    // Why: `None` marks a frame where `path` is not mounted.
    pub fn track(&self, path: &str) -> Vec<Option<Pose>> {
        self.frames.iter().map(|f| f.get(path).copied()).collect()
    }

    pub fn paths(&self) -> Vec<String> {
        let mut all: Vec<String> = self.frames.iter().flat_map(|f| f.keys().cloned()).collect();
        all.sort();
        all.dedup();
        all
    }

    pub fn overlay(&self, path: &str) -> bool {
        self.marks.iter().any(|m| m.overlay.contains(path))
    }

    pub fn looping(&self, path: &str) -> bool {
        self.marks.iter().any(|m| m.looping.contains(path))
    }
}

pub fn moved(a: &Pose, b: &Pose) -> bool {
    a[..OPACITY]
        .iter()
        .zip(&b[..OPACITY])
        .any(|(x, y)| (x - y).abs() > 0.01)
        || (a[OPACITY] - b[OPACITY]).abs() > 0.001
        || (a[SCALE] - b[SCALE]).abs() > 0.001
}
