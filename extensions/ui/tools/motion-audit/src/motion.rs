//! U1, continuous motion: a flow recorded from its first frame under
//! `rune::motion_gate`, whose findings are sorted into what a person sees
//! (a pop, a jump, a flicker, motion that never settles, motion on the first
//! frame), plus two checks of the audit's own: an element that mounts or
//! leaves in one frame at full opacity pops, and no motion an intent or key
//! starts outlasts the longest motion token.

use serde::Serialize;
use systemprompt_ui_components::theme::current;
use systemprompt_ui_components::theme::rune::motion_gate::{Finding, Run};

use crate::drive::{self, HZ, PLAY_FRAMES};
use crate::flow::{Act, Flow};
use crate::sample::{Film, OPACITY, Pose, moved};

// Why: a mount or exit smaller than this is a glyph or a caret, not a
// surface a person sees pop.
const POP_AREA: f32 = 2000.0;
const FULL: f32 = 0.99;
// Why: a motion token settles within this of its target; the store rests a
// travel of a few hundred points to under half a point at this epsilon.
const TOKEN_EPSILON: f32 = 0.002;

#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub class: &'static str,
    pub kind: String,
    pub element: String,
    pub frame: usize,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MotionScore {
    pub frames: usize,
    pub longest_motion_s: f64,
    pub token_ceiling_s: f64,
    pub issues: Vec<Issue>,
}

impl MotionScore {
    pub fn pass(&self) -> bool {
        self.issues.is_empty()
    }
}

// Why: the classes U1 names; a kind the gate adds later is reported under
// its own name.
fn class(kind: &str) -> &'static str {
    match kind {
        "fade-snap" | "snap" | "appear-then-jump" | "lands-unseen" | "remount" | "twice"
        | "text-swap" | "pop" | "pop-in" | "pop-out" => "pop",
        "jerk" | "reversal" | "overshoot" | "jiggle" | "stop-start" | "loop-jump" => "jump",
        "flicker" | "flash" | "changes-twice" => "flicker",
        "never-settles" | "wakes-after-end" | "scroll-commit" | "unpinned" | "over-token" => {
            "unsettled"
        },
        "load-motion" => "first-frame",
        _ => "other",
    }
}

fn issue(f: Finding) -> Issue {
    Issue {
        class: class(f.kind),
        kind: f.kind.to_owned(),
        element: f.element,
        frame: f.frame,
        detail: f.detail,
    }
}

pub fn token_ceiling() -> f64 {
    let m = &current().tokens(false).motion;
    let longest = [
        m.control,
        m.hover,
        m.press,
        m.overlay,
        m.disclosure,
        m.reflow,
        m.morph,
    ]
    .into_iter()
    .map(|s| s.settling_duration(TOKEN_EPSILON))
    .fold(0.0_f32, f32::max);
    f64::from(longest) + 2.0 / HZ
}

const fn area(p: &Pose) -> f32 {
    (p[2] - p[0]) * (p[3] - p[1])
}

// Why: a scroll mounts rows at full opacity by design, and frame 0 is the
// view loading, so only frames an intent or key landed on are judged.
fn pops(film: &Film, judged: &[usize]) -> Vec<Issue> {
    let mut out = Vec::new();
    for path in film.paths() {
        let track = film.track(&path);
        for i in judged.iter().copied().filter(|&i| i > 0 && i < track.len()) {
            let (before, now) = (track[i - 1], track[i]);
            let detail = match (before, now) {
                (None, Some(p)) if p[OPACITY] >= FULL && area(&p) >= POP_AREA => {
                    "mounts at full opacity in one frame"
                },
                (Some(p), None) if p[OPACITY] >= FULL && area(&p) >= POP_AREA => {
                    "leaves at full opacity in one frame: no exit"
                },
                _ => continue,
            };
            out.push(Issue {
                class: "pop",
                kind: "pop".to_owned(),
                element: path.clone(),
                frame: i,
                detail: detail.to_owned(),
            });
        }
    }
    out
}

// Why: the longest any element keeps moving after an intent or a key, up to
// the next act; a scroll glides on the toolkit's own spring and is left out.
fn longest(film: &Film, judged: &[usize]) -> (f64, Option<(String, usize)>) {
    let mut worst = (0.0, None);
    for path in film.paths() {
        let track = film.track(&path);
        for &start in judged {
            let end = film
                .acts
                .iter()
                .map(|a| a.0)
                .find(|&a| a > start)
                .unwrap_or(track.len());
            let last = (start + 1..end)
                .rev()
                .find(|&j| match (track[j - 1], track[j]) {
                    (Some(a), Some(b)) => moved(&a, &b),
                    (None, None) => false,
                    _ => true,
                });
            if let Some(last) = last {
                let secs = (last - start) as f64 / HZ;
                if secs > worst.0 {
                    worst = (secs, Some((path.clone(), start)));
                }
            }
        }
    }
    worst
}

fn play<S: 'static>(run: &mut Run<S>, film: &mut Film, frames: usize) {
    for _ in 0..frames {
        run.step();
        film.push(&run.rt);
    }
}

pub fn score<S: 'static>(flow: &Flow<S>) -> MotionScore {
    let mut run = Run::new(drive::start(flow), HZ);
    let mut film = Film::default();
    play(&mut run, &mut film, PLAY_FRAMES);
    for act in flow.acts {
        film.mark(act.label());
        run.act(act.label(), |rt| drive::apply(rt, act));
        film.push(&run.rt);
        play(&mut run, &mut film, PLAY_FRAMES - 1);
    }
    run.quiet();
    play(&mut run, &mut film, PLAY_FRAMES);
    let judged: Vec<usize> = film
        .acts
        .iter()
        .zip(flow.acts)
        .filter(|(_, act)| !matches!(act, Act::Scroll(_)))
        .map(|(a, _)| a.0)
        .collect();
    let mut issues: Vec<Issue> = run.finish().into_iter().map(issue).collect();
    issues.extend(pops(&film, &judged));
    let ceiling = token_ceiling();
    let (secs, at) = longest(&film, &judged);
    if let Some((element, frame)) = at.filter(|_| secs > ceiling) {
        issues.push(Issue {
            class: "unsettled",
            kind: "over-token".to_owned(),
            element,
            frame,
            detail: format!(
                "moves for {secs:.3} s, past the longest motion token's {ceiling:.3} s"
            ),
        });
    }
    MotionScore {
        frames: film.frames.len(),
        longest_motion_s: secs,
        token_ceiling_s: ceiling,
        issues,
    }
}
