//! Durations read from the frames: each entrance that fades from nothing
//! to full and each exit, in frames of the tour's clock, judged against the
//! theme's motion tokens. The `layout` spring moves a box, not its opacity,
//! so a tab's width or a disclosure is never timed here; nor is a loop.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_ui_components::theme::current;
use systemprompt_ui_components::theme::rune::Spring;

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
// Why: a spring lands once it is within a thousandth of its target, where
// Rune's store puts it at rest; from there to full it never draws again.
const SPRUNG: f32 = 0.999;
// Why: ten seconds of frames; no spring token takes longer to settle.
const SPRING_CAP: usize = 600;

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

// Why: the frames the drawer spring takes from rest to full, read the way a
// fade is read (first frame shown to first frame at full).
pub(super) fn spring_frames(spring: Spring) -> usize {
    let mut frame = 1;
    while frame < SPRING_CAP {
        let (at, _) = spring.sample(0.0, 0.0, 1.0, seconds(frame));
        if at >= SPRUNG {
            break;
        }
        frame += 1;
    }
    frame
}

// Why: a panel arriving on its spring takes at least the spring's own run
// from rest to full; a drag that holds it part way only makes the run
// longer, and a timed fade shorter than the spring is not the spring. A
// panel leaving on it takes at most that run: it may leave from part way
// (closed before it had opened) and is gone once it fades from sight, but
// nothing holds it, so an exit longer than the spring is not the spring.
pub(super) fn on_spring(frames: usize, way: Way, spring: Spring) -> bool {
    let run = spring_frames(spring);
    match way {
        Way::Enter => frames + 1 >= run,
        Way::Exit => frames <= run + 1,
    }
}

// Why: an arrival on the drawer longer than the spring's own run was held
// by a person's drag, which follows the finger under reduced motion too; it
// is direct manipulation, not motion the setting turns off.
pub(super) fn held(t: &Timed, sprung: &BTreeSet<String>, spring: Spring) -> bool {
    t.way == Way::Enter && sprung.contains(&t.path) && t.frames > spring_frames(spring) + 1
}

pub(super) fn drawer_spring() -> Spring {
    current().tokens(false).motion.drawer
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

pub(super) fn off_token(
    timed: &[Timed],
    tokens: &[f32],
    sprung: &BTreeSet<String>,
    spring: Spring,
) -> Vec<String> {
    timed
        .iter()
        .filter(|t| {
            let on = on_token(t.frames, tokens);
            if sprung.contains(&t.path) {
                !(on || on_spring(t.frames, t.way, spring))
            } else {
                !on
            }
        })
        .map(|t| format!("{}, not a motion token", describe(t)))
        .collect()
}
