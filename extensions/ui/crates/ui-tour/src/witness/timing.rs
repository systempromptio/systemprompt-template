//! Durations read from the frames: each entrance that fades from nothing
//! to full and each exit, in frames of the tour's clock, judged against the
//! theme's motion tokens. The `layout` spring moves a box, not its opacity,
//! so a tab's width or a disclosure is never timed here; nor is a loop.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_ui_components::theme::current;

// Why: the tour's frame step (`capture::STEP`), in seconds.
const FRAME_S: f32 = 1.0 / 60.0;
// Why: a fade has begun once it shows at all, and finished at full; on
// Fluent's decelerate curve full is reached within a frame of the end.
const BEGUN: f32 = 0.001;
const FULL: f32 = 0.9999;
// Why: a duration read from frames is known to a frame either side: the
// change lands between two frames and its end rounds to one.
const TOLERANCE_S: f32 = FRAME_S;
const MS: f32 = 1000.0;

/// Whether a timed change brought an element in or took it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    Enter,
    Exit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Timed {
    pub path: String,
    pub way: Way,
    pub frames: usize,
}

#[derive(Default)]
pub(super) struct Fades {
    begun: BTreeMap<String, usize>,
    ended: BTreeMap<String, usize>,
    exits: BTreeMap<String, (usize, usize)>,
}

impl Fades {
    pub(super) fn mounted(&mut self, path: &str) {
        self.begun.remove(path);
        self.ended.remove(path);
    }

    pub(super) fn opacity(&mut self, path: &str, opacity: f32, frame: usize) {
        if opacity <= BEGUN || self.ended.contains_key(path) {
            return;
        }
        self.begun.entry(path.to_owned()).or_insert(frame);
        if opacity >= FULL {
            self.ended.insert(path.to_owned(), frame);
        }
    }

    // Why: an exit runs from the first frame it is drawn leaving to the
    // last; one that leaves again later starts a new run.
    pub(super) fn leaving(&mut self, path: &str, frame: usize) {
        let run = self.exits.entry(path.to_owned()).or_insert((frame, frame));
        if run.1 + 1 != frame && run.1 != frame {
            *run = (frame, frame);
        }
        run.1 = frame;
    }

    pub(super) fn timed(&self, looped: &BTreeSet<String>) -> Vec<Timed> {
        let enters = self.ended.iter().filter_map(|(path, &end)| {
            // Why: a fade first shows a frame after it starts; one that
            // shows at full on its first frame landed at once.
            let begun = *self.begun.get(path)?;
            let frames = if end > begun { end - begun + 1 } else { 0 };
            Some(Timed {
                path: path.clone(),
                way: Way::Enter,
                frames,
            })
        });
        let exits = self.exits.iter().map(|(path, &(first, last))| Timed {
            path: path.clone(),
            way: Way::Exit,
            frames: last - first + 1,
        });
        enters
            .chain(exits)
            .filter(|t| t.frames > 0 && !looped.contains(&t.path))
            .collect()
    }
}

pub(super) fn tokens() -> [f32; 4] {
    let m = &current().tokens(false).motion;
    [m.fast, m.normal, m.slow, m.emphasis]
}

fn seconds(frames: usize) -> f32 {
    frames as f32 * FRAME_S
}

pub(super) fn on_token(frames: usize, tokens: &[f32]) -> bool {
    let took = seconds(frames);
    tokens.iter().any(|t| (took - t).abs() <= TOLERANCE_S)
}

pub(super) fn describe(t: &Timed) -> String {
    let way = match t.way {
        Way::Enter => "enters",
        Way::Exit => "leaves",
    };
    format!("{:?} {way} over {:.0} ms", t.path, seconds(t.frames) * MS)
}

pub(super) fn off_token(timed: &[Timed], tokens: &[f32]) -> Vec<String> {
    timed
        .iter()
        .filter(|t| !on_token(t.frames, tokens))
        .map(|t| format!("{}, not a motion token", describe(t)))
        .collect()
}
