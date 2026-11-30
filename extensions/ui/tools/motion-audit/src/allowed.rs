//! The only motion allowed (05-native-feel section 4), as a judge of one
//! element over the frames after one act. Everything not in the table is
//! instant: an overlay (a menu, popover, picker, tooltip or dialog) fades
//! in within 100 ms and out within 80 ms, travelling at most 4 points and
//! never scaling; a panel changes width within 150 ms; a disclosure changes
//! height within 120 ms; neither bounces. A running indicator is a loop and
//! is judged by `motion`, not here. Under reduced motion a panel is
//! instant.

use crate::drive::HZ;
use crate::sample::{OPACITY, Pose, SCALE};

pub const OVERLAY_IN_S: f64 = 0.100;
pub const OVERLAY_OUT_S: f64 = 0.080;
pub const OVERLAY_TRAVEL: f32 = 4.0;
pub const PANEL_S: f64 = 0.150;
pub const DISCLOSURE_S: f64 = 0.120;
// Why: a spring's tail under a quarter point a frame is not seen, and two
// frames absorb the frame an act lands on and the rounding of the last.
const SEEN_PT: f32 = 0.25;
const SEEN_OPACITY: f32 = 0.004;
const SEEN_SCALE: f32 = 0.002;
const SLACK_FRAMES: f64 = 2.0;
const TOLERANCE: f32 = 0.5;

/// What one element did after one act.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Still,
    Fade,
    Panel,
    Disclosure,
    Both,
}

/// One element's frames after an act, `None` where it is not mounted.
pub struct Window<'a> {
    pub track: &'a [Option<Pose>],
    pub overlay: bool,
    pub reduced: bool,
}

/// A breach of the table: its kind, the frame it ends on (from the act) and
/// what a person sees.
pub type Breach = (&'static str, usize, String);

fn secs(frames: usize) -> f64 {
    frames as f64 / HZ
}

fn over(frames: usize, limit: f64) -> bool {
    secs(frames) > limit + SLACK_FRAMES / HZ
}

struct Seen {
    last_edge: [Option<usize>; 4],
    last_fade: Option<usize>,
    scaled: Option<usize>,
    bounce: Option<usize>,
}

fn seen(track: &[Option<Pose>]) -> Seen {
    let mut s = Seen {
        last_edge: [None; 4],
        last_fade: None,
        scaled: None,
        bounce: None,
    };
    let mut sign = [0.0_f32; 4];
    for j in 1..track.len() {
        if let Some(p) = track[j].filter(|p| p[OPACITY] > 0.0) {
            if (p[SCALE] - 1.0).abs() > SEEN_SCALE && s.scaled.is_none() {
                s.scaled = Some(j);
            }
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
// content that rewraps beside it moves on both axes within its time.
pub fn judge(w: &Window<'_>, panel_moving: bool) -> Option<Breach> {
    let s = seen(w.track);
    if let Some(j) = s.scaled {
        return Some(("scale", j, "is drawn scaled: nothing scales".to_owned()));
    }
    match kind(w) {
        Kind::Still => None,
        Kind::Fade => fade(w, &s),
        Kind::Panel => timed(&s, "panel", if w.reduced { 0.0 } else { PANEL_S }),
        Kind::Disclosure => timed(&s, "disclosure", DISCLOSURE_S),
        Kind::Both if panel_moving && !w.reduced => timed(&s, "reflow", PANEL_S),
        Kind::Both => {
            let j = last_moved(&s).unwrap_or_default();
            Some(("flight", j, "moves across and down: a flight".to_owned()))
        },
    }
}

fn fade(w: &Window<'_>, s: &Seen) -> Option<Breach> {
    let j = s.last_fade.unwrap_or_default();
    if !w.overlay {
        return Some(("fade", j, "fades; only an overlay fades".to_owned()));
    }
    let (limit, word) = if fading_in(w.track) {
        (OVERLAY_IN_S, "in")
    } else {
        (OVERLAY_OUT_S, "out")
    };
    if over(j, limit) {
        return Some((
            "slow-fade",
            j,
            format!("fades {word} for {:.3} s, over {limit} s", secs(j)),
        ));
    }
    let moved = travel(w.track);
    if moved > OVERLAY_TRAVEL + TOLERANCE {
        return Some((
            "travel",
            j,
            format!("travels {moved:.1} points while it fades, over {OVERLAY_TRAVEL}"),
        ));
    }
    None
}

fn timed(s: &Seen, what: &'static str, limit: f64) -> Option<Breach> {
    let j = last_moved(s).unwrap_or_default();
    if let Some(b) = s.bounce {
        return Some(("bounce", b, format!("a {what} change turns back: a bounce")));
    }
    over(j, limit).then(|| {
        (
            "slow",
            j,
            format!("a {what} change runs {:.3} s, over {limit} s", secs(j)),
        )
    })
}
