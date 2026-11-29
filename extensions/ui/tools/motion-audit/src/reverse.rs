//! U2, interruptible: each transition played forward, then taken back at a
//! quarter, half and three quarters of its run. Every keyed element must
//! keep its place (no step between frames larger than the largest the
//! uninterrupted run took, plus a point), keep its speed through the
//! reversal (its per-frame step changes by at most a point there), and come
//! to rest where it started, or gone, within the play window.

use serde::Serialize;

use crate::drive::{self, PLAY_FRAMES};
use crate::flow::{Flow, Reversible};
use crate::sample::{Film, OPACITY, Pose, moved};

pub const FRACTIONS: [f64; 3] = [0.25, 0.5, 0.75];
const POINT: f32 = 1.0;
const REST: f32 = 0.5;
// Why: opacity is held to a tenth per frame beyond the run's own fades,
// the opacity counterpart of a point of travel.
const OPACITY_STEP: f32 = 0.1;
// Why: under this many frames a transition is a cut; U1 judges it, and
// there is no midpoint to reverse at.
const MIN_FRAMES: usize = 4;

#[derive(Debug, Clone, Serialize)]
pub struct Reversal {
    pub transition: &'static str,
    pub fraction: f64,
    pub forward_frames: usize,
    pub reversed_at: usize,
    pub problems: Vec<String>,
}

impl Reversal {
    pub fn pass(&self) -> bool {
        self.problems.is_empty()
    }
}

fn settle<S: 'static>(
    rt: &mut systemprompt_ui_components::theme::rune::Runtime<S>,
    film: &mut Film,
    frames: usize,
) {
    for _ in 0..frames {
        rt.frame(drive::DT);
        film.push(rt);
    }
}

// Why: frames from the forward act to the last frame anything moved.
fn forward_frames<S: 'static>(flow: &Flow<S>, t: &Reversible<S>) -> (usize, Vec<f32>) {
    let mut rt = drive::start(flow);
    let mut film = Film::default();
    settle(&mut rt, &mut film, PLAY_FRAMES);
    let start = film.frames.len();
    rt.update(|s, _| (t.forward)(s));
    settle(&mut rt, &mut film, PLAY_FRAMES);
    let last = (start..film.frames.len())
        .rev()
        .find(|&j| film.frames[j] != film.frames[j - 1])
        .map_or(0, |j| j - start + 1);
    (last, largest_steps(&film, start))
}

// Why: per edge and opacity, the largest step the uninterrupted run takes;
// a reversal may move as fast as the transition itself, no faster.
fn largest_steps(film: &Film, from: usize) -> Vec<f32> {
    let mut big = vec![0.0_f32; OPACITY + 1];
    for path in film.paths() {
        let track = film.track(&path);
        for j in from.max(1)..track.len() {
            if let (Some(a), Some(b)) = (track[j - 1], track[j]) {
                for (k, m) in big.iter_mut().enumerate() {
                    *m = m.max((b[k] - a[k]).abs());
                }
            }
        }
    }
    big
}

fn check_track(
    path: &str,
    track: &[Option<Pose>],
    (r, start): (usize, Option<Pose>),
    big: &[f32],
    problems: &mut Vec<String>,
) {
    for j in 1..track.len() {
        let (Some(a), Some(b)) = (track[j - 1], track[j]) else {
            continue;
        };
        for k in 0..=OPACITY {
            let limit = big[k] + if k == OPACITY { OPACITY_STEP } else { POINT };
            if (b[k] - a[k]).abs() > limit {
                problems.push(format!(
                    "{path}: jumps {:.2} at frame {j}",
                    (b[k] - a[k]).abs()
                ));
                return;
            }
        }
    }
    if let (Some(Some(p)), Some(Some(a)), Some(Some(b))) =
        (track.get(r - 2), track.get(r - 1), track.get(r))
    {
        for k in 0..OPACITY {
            let (before, after) = (a[k] - p[k], b[k] - a[k]);
            if (after - before).abs() > POINT {
                problems.push(format!(
                    "{path}: speed {before:.2} becomes {after:.2} pt a frame at the reversal"
                ));
                return;
            }
        }
    }
    let end = track.last().copied().flatten();
    let tail = &track[track.len().saturating_sub(10)..];
    let still = tail.windows(2).all(|w| match (w[0], w[1]) {
        (Some(a), Some(b)) => !moved(&a, &b),
        (None, None) => true,
        _ => false,
    });
    let home = match (start, end) {
        (Some(s), Some(e)) => s.iter().zip(&e).all(|(x, y)| (x - y).abs() <= REST),
        (None, Some(e)) => e[OPACITY] <= 0.01,
        (_, None) => true,
    };
    if !still || !home {
        problems.push(format!("{path}: does not come to rest where it started"));
    }
}

fn reverse_at<S: 'static>(flow: &Flow<S>, t: &Reversible<S>, at: usize) -> Vec<String> {
    let mut rt = drive::start(flow);
    let mut film = Film::default();
    settle(&mut rt, &mut film, PLAY_FRAMES);
    let begin = film.frames.len() - 1;
    let before = film.frames[begin].clone();
    rt.update(|s, _| (t.forward)(s));
    settle(&mut rt, &mut film, at);
    let r = film.frames.len();
    rt.update(|s, _| (t.back)(s));
    settle(&mut rt, &mut film, PLAY_FRAMES);
    let (_, big) = forward_frames(flow, t);
    let mut problems = Vec::new();
    for path in film.paths() {
        let track = film.track(&path);
        let start = before.get(&path).copied();
        check_track(
            &path,
            &track[begin..],
            (r - begin, start),
            &big,
            &mut problems,
        );
    }
    problems
}

pub fn score<S: 'static>(flow: &Flow<S>) -> Vec<Reversal> {
    let mut out = Vec::new();
    for t in flow.transitions {
        let (frames, _) = forward_frames(flow, t);
        for fraction in FRACTIONS {
            let at = ((frames as f64) * fraction).round() as usize;
            let problems = if frames < MIN_FRAMES {
                vec![format!(
                    "{} runs {frames} frames: a cut, not a transition",
                    t.name
                )]
            } else {
                reverse_at(flow, t, at.max(1))
            };
            out.push(Reversal {
                transition: t.name,
                fraction,
                forward_frames: frames,
                reversed_at: at,
                problems,
            });
        }
    }
    out
}
