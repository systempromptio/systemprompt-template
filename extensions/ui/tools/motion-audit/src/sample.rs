//! What the audit reads of each frame: every keyed element's edges and
//! opacity, by its tree path, exiting elements included, since an exit is
//! motion too.

use std::collections::BTreeMap;

use systemprompt_ui_components::theme::rune::Runtime;

/// Left, top, right and bottom edges in points, then opacity.
pub type Pose = [f32; 5];

pub const OPACITY: usize = 4;

/// One frame: each keyed element's pose, by path.
pub type Frame = BTreeMap<String, Pose>;

pub fn frame<S: 'static>(rt: &Runtime<S>) -> Frame {
    rt.elements()
        .into_iter()
        .filter(|e| e.key.is_some())
        .map(|e| {
            let [x, y, w, h] = e.rect;
            (e.path, [x, y, x + w, y + h, e.opacity])
        })
        .collect()
}

/// The frames of a run, with the frames an act landed on.
#[derive(Default)]
pub struct Film {
    pub frames: Vec<Frame>,
    pub acts: Vec<(usize, &'static str)>,
}

impl Film {
    pub fn push<S: 'static>(&mut self, rt: &Runtime<S>) {
        self.frames.push(frame(rt));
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
}

pub fn moved(a: &Pose, b: &Pose) -> bool {
    a[..OPACITY]
        .iter()
        .zip(&b[..OPACITY])
        .any(|(x, y)| (x - y).abs() > 0.01)
        || (a[OPACITY] - b[OPACITY]).abs() > 0.001
}
