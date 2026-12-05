//! The only motion allowed (05-native-feel section 4.1, Fluent's), as a
//! judge of one element over the frames after one act. Everything not in
//! the table is instant, and under reduced motion everything is:
//!
//! | Where | Motion | Limit |
//! |---|---|---|
//! | flyout, menu, tooltip | 8 pt rise, fade | `normal` in, `fast` out |
//! | dialog | fade, scale from 0.98 | `slow` in, `fast` out |
//! | a new message | 4 pt rise, fade, once | `normal`, never out |
//! | tab, disclosure, panel | `layout` spring | no overshoot |
//!
//! Hover and press are a colour change over `fast` (the kit's
//! `motion::pressable`), which a pose does not show; a connected flight, a
//! list's stagger, streaming text and the running indicator and signature
//! moments are judged over the whole film by `motion`. Durations are the
//! theme's motion tokens, read from the tokens.

use systemprompt_ui_components::theme::current;

use crate::drive::HZ;
use crate::sample::{OPACITY, Pose, SCALE};

// Why: a spring's tail under a quarter point a frame is not seen, and a
// duration read from frames is known to two frames: the act lands on one
// and the last change rounds to another.
const SEEN_PT: f32 = 0.25;
const SEEN_OPACITY: f32 = 0.004;
const SEEN_SCALE: f32 = 0.002;
const SLACK_FRAMES: f64 = 2.0;
const TOLERANCE: f32 = 0.5;
// Why: the `layout` spring is critically damped with a response of
// `slow`; it is within a quarter point of rest by twice its response.
const SPRING_SETTLE: f64 = 2.0;

/// What one element did after one act.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Still,
    Fade,
    Panel,
    Disclosure,
    Both,
}

/// One element's frames after an act, `None` where it is not mounted;
/// whether it belongs to an overlay, and to a dialog among them.
#[derive(Debug)]
pub struct Window<'a> {
    pub track: &'a [Option<Pose>],
    pub overlay: bool,
    pub dialog: bool,
    pub reduced: bool,
}

/// A breach of the table: its kind, the frame it ends on (from the act) and
/// what a person sees.
pub type Breach = (&'static str, usize, String);

/// The table's figures, from the theme's motion tokens (seconds, points).
#[derive(Debug, Clone, Copy)]
pub struct Fluent {
    pub fast: f64,
    pub normal: f64,
    pub slow: f64,
    pub flyout_rise: f32,
    pub message_rise: f32,
    pub dialog_from: f32,
}

pub fn fluent() -> Fluent {
    let m = &current().tokens(false).motion;
    Fluent {
        fast: f64::from(m.fast),
        normal: f64::from(m.normal),
        slow: f64::from(m.slow),
        flyout_rise: m.flyout_rise,
        message_rise: m.message_rise,
        dialog_from: m.dialog_from,
    }
}

const fn secs(frames: usize) -> f64 {
    frames as f64 / HZ
}

const fn on(frames: usize, token: f64) -> bool {
    (secs(frames) - token).abs() <= SLACK_FRAMES / HZ
}

const fn over(frames: usize, limit: f64) -> bool {
    secs(frames) > limit + SLACK_FRAMES / HZ
}

struct Seen {
    last_edge: [Option<usize>; 4],
    last_fade: Option<usize>,
    least_scale: Option<(usize, f32)>,
    bounce: Option<usize>,
}

fn seen(track: &[Option<Pose>]) -> Seen {
    let mut s = Seen {
        last_edge: [None; 4],
        last_fade: None,
        least_scale: None,
        bounce: None,
    };
    let mut sign = [0.0f32; 4];
    for j in 1..track.len() {
        if let Some(p) = track[j].filter(|p| p[OPACITY] > 0.0)
            && (p[SCALE] - 1.0).abs() > SEEN_SCALE
            && s.least_scale.is_none_or(|(_, least)| p[SCALE] < least)
        {
            s.least_scale = Some((j, p[SCALE]));
        }
        let (Some(a), Some(b)) = (track[j - 1], track[j]) else {
            continue;
        };
        for k in 0..4 {
            let d = b[k] - a[k];
            if d.abs() > SEEN_PT {
                s.last_edge[k] = Some(j);
                if sign[k] * d < 0.0 && s.bounce.is_none() {
                    s.bounce = Some(j);
                }
                sign[k] = d.signum();
            }
        }
        if (b[OPACITY] - a[OPACITY]).abs() > SEEN_OPACITY {
            s.last_fade = Some(j);
        }
    }
    s
}

fn travel(track: &[Option<Pose>]) -> f32 {
    let mounted: Vec<Pose> = track.iter().flatten().copied().collect();
    let Some(first) = mounted.first() else {
        return 0.0;
    };
    mounted
        .iter()
        .flat_map(|p| (0..4).map(move |k| (p[k] - first[k]).abs()))
        .fold(0.0, f32::max)
}

// Why: a fade's direction is read from its ends: mounted at the end and
// fainter at the start is an entrance.
fn fading_in(track: &[Option<Pose>]) -> bool {
    let first = track.iter().flatten().next().map(|p| p[OPACITY]);
    let last = track.last().copied().flatten().map(|p| p[OPACITY]);
    match (first, last) {
        (Some(a), Some(b)) => b >= a,
        (_, None) => false,
        (None, Some(_)) => true,
    }
}

pub fn kind(w: &Window<'_>) -> Kind {
    let s = seen(w.track);
    let horizontal = s.last_edge[0].is_some() || s.last_edge[2].is_some();
    let vertical = s.last_edge[1].is_some() || s.last_edge[3].is_some();
    match (s.last_fade.is_some(), horizontal, vertical) {
        (true, _, _) => Kind::Fade,
        (false, true, true) => Kind::Both,
        (false, true, false) => Kind::Panel,
        (false, false, true) => Kind::Disclosure,
        (false, false, false) => Kind::Still,
    }
}

fn last_moved(s: &Seen) -> Option<usize> {
    s.last_edge.iter().flatten().copied().max()
}

// Why: `panel_moving` says a panel's width changed after the same act, so
// content that rewraps beside it moves on both axes on the same spring.
pub fn judge(w: &Window<'_>, panel_moving: bool) -> Option<Breach> {
    let f = fluent();
    let s = seen(w.track);
    let kind = kind(w);
    if w.reduced && kind != Kind::Still {
        let j = s.last_fade.or_else(|| last_moved(&s)).unwrap_or_default();
        let why = "moves under reduced motion; it lands at once".to_owned();
        return Some(("reduced", j, why));
    }
    if let Some((j, least)) = s.least_scale {
        let dialog = w.dialog && least + SEEN_SCALE >= f.dialog_from;
        if !dialog {
            let why = format!(
                "is drawn at {least:.3} of its size; only a dialog grows, from {}",
                f.dialog_from
            );
            return Some(("scale", j, why));
        }
    }
    let spring = f.slow * SPRING_SETTLE;
    match kind {
        Kind::Still => None,
        Kind::Fade => fade(w, &s, &f),
        Kind::Panel => timed(&s, "panel", spring),
        Kind::Disclosure => timed(&s, "disclosure", spring),
        Kind::Both if panel_moving => timed(&s, "reflow", spring),
        Kind::Both => {
            let j = last_moved(&s).unwrap_or_default();
            Some(("flight", j, "moves across and down: a flight".to_owned()))
        },
    }
}

fn fade(w: &Window<'_>, s: &Seen, f: &Fluent) -> Option<Breach> {
    let j = s.last_fade.unwrap_or_default();
    let entering = fading_in(w.track);
    if !w.overlay && !entering {
        return Some(("fade", j, "fades out; only an overlay fades out".to_owned()));
    }
    let (token, word, name) = match (entering, w.overlay, w.dialog) {
        (false, ..) => (f.fast, "out", "fast"),
        (true, true, true) => (f.slow, "in", "slow"),
        _ => (f.normal, "in", "normal"),
    };
    if !on(j, token) {
        let took = secs(j);
        let why = format!("fades {word} over {took:.3} s, not `{name}` ({token} s)");
        return Some(("off-token", j, why));
    }
    let rise = match (entering, w.overlay, w.dialog) {
        (false, ..) => 0.0,
        // Why: a dialog grows from 0.98 of its size, which moves its edges
        // by a hundredth of its size each side; it travels nowhere.
        (true, true, true) => return None,
        (true, true, false) => f.flyout_rise,
        (true, false, _) => f.message_rise,
    };
    let moved = travel(w.track);
    (moved > rise + TOLERANCE).then(|| {
        (
            "travel",
            j,
            format!("travels {moved:.1} points while it fades {word}, over {rise}"),
        )
    })
}

fn timed(s: &Seen, what: &'static str, limit: f64) -> Option<Breach> {
    let j = last_moved(s).unwrap_or_default();
    if let Some(b) = s.bounce {
        return Some((
            "bounce",
            b,
            format!("a {what} change turns back: an overshoot"),
        ));
    }
    over(j, limit).then(|| {
        (
            "slow",
            j,
            format!(
                "a {what} change runs {:.3} s, past the `layout` spring's {limit:.3} s",
                secs(j)
            ),
        )
    })
}
