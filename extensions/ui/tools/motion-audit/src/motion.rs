//! N1, Fluent motion only: a flow recorded from its first frame, every act's
//! frames judged against the only motion allowed (`allowed`), in full and in
//! reduced motion.
//!
//! Beside the table it fails a shared-element flight that is not a connected
//! animation (onto a `session:` key) and more than one connected flight after
//! one act, text revealed word by word, a list's stagger past Fluent's bound (8
//! rows 20 ms apart), more than one running indicator at once, a signature
//! moment (section 4.2) drawn while the environment says effects are off, and
//! anything still moving once the flow has gone quiet that is not a loop. Under
//! reduced motion nothing moves, flies, staggers or draws a signature moment.

use serde::Serialize;
use systemprompt_ui_components::theme::rune::Runtime;

use crate::allowed::{self, Kind, Window};
use crate::drive::{self, PLAY_FRAMES};
use crate::flow::Flow;
use crate::sample::{Film, OPACITY, moved};

// Why: siblings that finish entering two frames apart were held apart.
const STAGGER_FRAMES: usize = 2;
// Why: Fluent's list stagger is at most 8 rows 20 ms apart, 140 ms from the
// first to the last, 9 frames at 60 a second, with the rounding allowance.
const STAGGER_LIMIT: usize = 9 + STAGGER_FRAMES;
const QUIET_FRAMES: usize = 10;

#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub kind: String,
    pub element: String,
    pub frame: usize,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MotionScore {
    pub frames: usize,
    pub issues: Vec<Issue>,
}

impl MotionScore {
    pub const fn pass(&self) -> bool {
        self.issues.is_empty()
    }
}

fn issue(kind: &str, element: &str, frame: usize, detail: String) -> Issue {
    Issue {
        kind: kind.to_owned(),
        element: element.to_owned(),
        frame,
        detail,
    }
}

fn play<S: 'static>(rt: &mut Runtime<S>, film: &mut Film, frames: usize) {
    for _ in 0..frames {
        drive::step(rt);
        film.push(rt);
    }
}

fn record<S: 'static>(flow: &Flow<S>, reduced: bool) -> Film {
    let mut rt = drive::start(flow, reduced);
    let mut film = Film::default();
    play(&mut rt, &mut film, PLAY_FRAMES);
    for act in flow.acts {
        film.mark(act.label());
        drive::apply(&mut rt, act);
        play(&mut rt, &mut film, PLAY_FRAMES);
    }
    film
}

// Why: the load is a window of its own from the first frame, which lands at
// once; every act's window runs from the frame before it to the next act.
fn windows(film: &Film) -> Vec<(usize, usize)> {
    let mut starts: Vec<usize> = vec![1];
    starts.extend(film.acts.iter().map(|a| a.0));
    let len = film.frames.len();
    starts
        .iter()
        .enumerate()
        .map(|(n, &s)| (s - 1, starts.get(n + 1).copied().unwrap_or(len)))
        .collect()
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(p, _)| p)
}

fn table(film: &Film, reduced: bool, out: &mut Vec<Issue>) {
    let paths: Vec<String> = film
        .paths()
        .into_iter()
        .filter(|p| !film.looping(p) && !film.flying(p))
        .collect();
    for (from, to) in windows(film) {
        let window = |path: &str| -> Vec<_> { film.track(path)[from..to].to_vec() };
        let panel_moving = paths.iter().any(|p| {
            let track = window(p);
            let w = Window {
                track: &track,
                overlay: film.overlay(p),
                dialog: film.dialog(p),
                reduced,
            };
            allowed::kind(&w) == Kind::Panel
        });
        let mut entered: Vec<(&str, usize, usize)> = Vec::new();
        for path in &paths {
            let track = window(path);
            let w = Window {
                track: &track,
                overlay: film.overlay(path),
                dialog: film.dialog(path),
                reduced,
            };
            if let Some((kind, at, detail)) = allowed::judge(&w, panel_moving) {
                out.push(issue(kind, path, from + at, detail));
            }
            let mount = track.iter().position(Option::is_some).filter(|&m| m > 0);
            let full = track
                .iter()
                .position(|p| p.is_some_and(|p| p[OPACITY] >= 0.99));
            if let (Some(m), Some(f)) = (mount, full) {
                entered.push((parent(path), m, f));
            }
        }
        entered.sort_unstable();
        for group in entered.chunk_by(|a, b| a.0 == b.0 && a.1 == b.1) {
            let first = group.iter().map(|e| e.2).min().unwrap_or_default();
            let last = group.iter().map(|e| e.2).max().unwrap_or_default();
            let limit = if reduced {
                STAGGER_FRAMES
            } else {
                STAGGER_LIMIT + 1
            };
            if last - first >= limit {
                out.push(issue(
                    "stagger",
                    group[0].0,
                    from + last,
                    format!("its children enter {} frames apart", last - first),
                ));
            }
        }
    }
}

// Why: one connected flight per navigation: the flights after each act
// are counted apart.
fn flights(film: &Film, out: &mut Vec<Issue>) {
    for (from, to) in windows(film) {
        let mut seen: Vec<&String> = Vec::new();
        for m in &film.marks[from..to] {
            for f in &m.connected {
                if !seen.contains(&f) {
                    seen.push(f);
                }
            }
        }
        if seen.len() > 1 {
            let detail = format!(
                "{} connected flights after one act; one is allowed",
                seen.len()
            );
            out.push(issue("flights", seen[1], to, detail));
        }
    }
}

// Why: under reduced motion a connected flight lands at once and no
// signature moment is drawn.
fn reduced_marks(film: &Film, out: &mut Vec<Issue>) {
    for (i, m) in film.marks.iter().enumerate() {
        if let Some(flight) = m.connected.first() {
            let detail = "a flight under reduced motion".to_owned();
            out.push(issue("reduced-flight", flight, i, detail));
        }
        if let Some(path) = m.signatures.first() {
            let detail = "a signature moment under reduced motion".to_owned();
            out.push(issue("reduced-signature", path, i, detail));
        }
    }
}

fn marks(film: &Film, out: &mut Vec<Issue>) {
    flights(film, out);
    for (i, m) in film.marks.iter().enumerate() {
        if !m.effects
            && let Some(path) = m.signatures.first()
        {
            let detail = "a signature moment drawn with effects off".to_owned();
            out.push(issue("signature", path, i, detail));
        }
        if let Some(flight) = m.matched.first() {
            out.push(issue(
                "flight",
                flight,
                i,
                "a shared-element flight".to_owned(),
            ));
        }
        if let Some(path) = m.revealing.first() {
            out.push(issue(
                "reveal",
                path,
                i,
                "text revealed word by word".to_owned(),
            ));
        }
        if m.indicators > 1 {
            let detail = format!(
                "{} running indicators at once; one is allowed",
                m.indicators
            );
            out.push(issue("indicators", "", i, detail));
        }
    }
}

fn quiet(film: &Film, out: &mut Vec<Issue>) {
    let len = film.frames.len();
    for path in film.paths().into_iter().filter(|p| !film.looping(p)) {
        let track = film.track(&path);
        let tail = &track[len.saturating_sub(QUIET_FRAMES)..];
        let moving = tail.windows(2).any(|w| match (w[0], w[1]) {
            (Some(a), Some(b)) => moved(&a, &b),
            _ => false,
        });
        if moving {
            let detail = "still moves once the flow is quiet".to_owned();
            out.push(issue("never-settles", &path, len, detail));
        }
    }
}

// Why: one issue per kind and element is enough to read; the rest repeat it.
fn dedup(mut issues: Vec<Issue>) -> Vec<Issue> {
    let mut seen = std::collections::BTreeSet::new();
    issues.retain(|i| seen.insert((i.kind.clone(), i.element.clone())));
    issues
}

pub fn score<S: 'static>(flow: &Flow<S>) -> MotionScore {
    let mut issues = Vec::new();
    let full = record(flow, false);
    table(&full, false, &mut issues);
    marks(&full, &mut issues);
    quiet(&full, &mut issues);
    let reduced = record(flow, true);
    let mut slow = Vec::new();
    table(&reduced, true, &mut slow);
    reduced_marks(&reduced, &mut issues);
    issues.extend(slow.into_iter().map(|mut i| {
        i.kind = format!("reduced-{}", i.kind);
        i
    }));
    MotionScore {
        frames: full.frames.len(),
        issues: dedup(issues),
    }
}
