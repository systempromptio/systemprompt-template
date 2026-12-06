//! The welcome typed in as if live.
//!
//! From the phrase's segments and the time
//! since the welcome appeared, how much of it shows. Pure and seeded, so a
//! phrase types the same way for the same seed; the host drives the clock.
//! Characters are Rust chars, so a step never shows half a letter.

use super::phrase::HeroSegment;

// Why: behaviour constants of the typing schedule, not theme values: the
// pause before the first key, the keystroke gap, its human wobble and the
// longest a phrase may take.
pub const START_MS: f64 = 250.0;
pub const CHAR_MS: f64 = 45.0;
pub const JITTER_MS: f64 = 15.0;
pub const MAX_MS: f64 = 1600.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Speed {
    pub seed: u32,
    pub start: f64,
}

impl Speed {
    #[must_use]
    pub const fn seeded(seed: u32) -> Self {
        Self {
            seed,
            start: START_MS,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypedRun {
    Text {
        text: String,
        mark: bool,
        typed: bool,
    },
    Cursor,
}

struct Mulberry32(u32);

impl Mulberry32 {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let s = self.0;
        let a = (s ^ (s >> 15)).wrapping_mul(1 | s);
        let b = a.wrapping_add((a ^ (a >> 7)).wrapping_mul(0x3d | a)) ^ a;
        f64::from(b ^ (b >> 14)) / 4_294_967_296.0
    }
}

fn length(segments: &[HeroSegment]) -> usize {
    segments.iter().map(|s| s.text.chars().count()).sum()
}

// Why: when each character shows, in ms since the welcome appeared.
#[must_use]
pub fn schedule(segments: &[HeroSegment], speed: Speed) -> Vec<f64> {
    let mut random = Mulberry32(speed.seed);
    let mut at = 0.0;
    let ends: Vec<f64> = (0..length(segments))
        .map(|_| {
            at += random.next().mul_add(2.0, -1.0).mul_add(JITTER_MS, CHAR_MS);
            at
        })
        .collect();
    let last = ends.last().copied().unwrap_or(1.0);
    let scale = (MAX_MS / last).min(1.0);
    ends.into_iter()
        .map(|end| end.mul_add(scale, speed.start).min(speed.start + MAX_MS))
        .collect()
}

#[must_use]
pub fn duration(segments: &[HeroSegment], speed: Speed) -> f64 {
    schedule(segments, speed)
        .last()
        .copied()
        .unwrap_or(speed.start)
}

#[must_use]
pub fn done(segments: &[HeroSegment], ms: f64, speed: Speed) -> bool {
    ms >= duration(segments, speed)
}

#[must_use]
pub fn count(segments: &[HeroSegment], ms: f64, speed: Speed) -> usize {
    schedule(segments, speed)
        .iter()
        .filter(|time| **time <= ms)
        .count()
}

// Why: the typed part of each segment at `ms`, marks kept, empty ones left
// out.
#[must_use]
pub fn visible(segments: &[HeroSegment], ms: f64, speed: Speed) -> Vec<HeroSegment> {
    visible_count(segments, count(segments, ms, speed))
}

// Why: the typed part of each segment once `shown` chars have typed.
#[must_use]
pub fn visible_count(segments: &[HeroSegment], shown: usize) -> Vec<HeroSegment> {
    runs(segments, shown)
        .into_iter()
        .filter_map(|run| match run {
            TypedRun::Text {
                text,
                mark,
                typed: true,
            } => Some(HeroSegment { text, mark }),
            _ => None,
        })
        .collect()
}

// Why: each segment split into its typed part and the rest, and the cursor
// right where the untyped text begins (at the end when all is typed).
#[must_use]
pub fn runs(segments: &[HeroSegment], shown: usize) -> Vec<TypedRun> {
    let mut out = Vec::new();
    let mut left = shown;
    let mut cursor = false;
    for segment in segments {
        let take = left.min(segment.text.chars().count());
        let split = segment
            .text
            .char_indices()
            .nth(take)
            .map_or(segment.text.len(), |(i, _)| i);
        let (typed, rest) = segment.text.split_at(split);
        if !typed.is_empty() {
            out.push(TypedRun::Text {
                text: typed.to_owned(),
                mark: segment.mark,
                typed: true,
            });
        }
        if !cursor && !rest.is_empty() {
            cursor = true;
            out.push(TypedRun::Cursor);
        }
        if !rest.is_empty() {
            out.push(TypedRun::Text {
                text: rest.to_owned(),
                mark: segment.mark,
                typed: false,
            });
        }
        left -= take;
    }
    if !cursor {
        out.push(TypedRun::Cursor);
    }
    out
}
