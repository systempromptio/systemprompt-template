//! The Drive browser's thumbnails, decoded once and kept by document and
//! revision.
//!
//! A placeholder or bytes this build cannot decode keep no image.
//! The asks that fetch them are paced by [`Asks`] (two at once, eight
//! seconds each, a card with none asked again three times, fifteen seconds
//! apart) and the bytes are kept across starts by [`DiskCache`].

use std::time::{Duration, Instant};

use systemprompt_drive::client::DriveThumbnail;
use systemprompt_ui_views::components::theme::rune::Pixels;

mod disk;
mod schedule;

pub use disk::{CAP as DISK_CAP, DiskCache};
pub use schedule::{ASK_LIMIT, ASK_TIMEOUT, Asks, Card, RETRY_AFTER, RETRY_TIMES};

// Why: the thumbnails kept at once; the oldest goes first.
const KEPT: usize = 256;

// Why: a thumbnail's document and the revision it was drawn from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ThumbKey {
    pub document: String,
    pub revision: String,
}

// Why: the decoded thumbnails, oldest first, and the asks that fetch them.
#[derive(Clone, Debug, Default)]
pub struct Thumbs {
    kept: Vec<(ThumbKey, Option<Pixels>)>,
    asks: Asks,
    armed: Option<Instant>,
}

#[must_use]
pub fn decode(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let image = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    Some((width, height, image.into_raw()))
}

impl Thumbs {
    // Why: whether the slot should ask the Drive for this one.
    #[must_use]
    pub fn wanted(&self, key: &ThumbKey) -> bool {
        !self.holds(key)
    }

    fn holds(&self, key: &ThumbKey) -> bool {
        self.kept.iter().any(|(k, _)| k == key)
    }

    #[must_use]
    pub fn image(&self, key: &ThumbKey) -> Option<&Pixels> {
        self.kept
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, image)| image.as_ref())
    }

    pub fn answered(&mut self, key: ThumbKey, thumb: &DriveThumbnail) -> Option<Pixels> {
        let image = match thumb {
            DriveThumbnail::Image { bytes, .. } => decode(bytes).map(|(w, h, rgba)| {
                let pixels = Pixels::new();
                pixels.set(w, h, rgba);
                pixels
            }),
            DriveThumbnail::Placeholder { .. } => None,
        };
        self.asks.answered(&key);
        self.kept.retain(|(k, _)| *k != key);
        if self.kept.len() == KEPT {
            self.kept.remove(0);
        }
        self.kept.push((key, image.clone()));
        image
    }

    // Why: the keys to ask the Drive for now, from the cards in the order
    // they stand; each is recorded in flight until it is heard.
    pub fn next_asks(&mut self, now: Instant, cards: &[Card]) -> Vec<ThumbKey> {
        let kept = &self.kept;
        self.asks
            .next(now, cards, |key| kept.iter().any(|(k, _)| k == key))
    }

    // Why: what the Drive answered for an ask: an image is kept; a
    // placeholder, an error or no answer counts as a miss and is asked
    // again later, a few times.
    pub fn heard(&mut self, key: ThumbKey, thumb: Option<&DriveThumbnail>, now: Instant) {
        match thumb {
            Some(image) if matches!(image, DriveThumbnail::Image { .. }) => {
                // Why: discard-ok: the decoded image is kept and read back by key.
                drop(self.answered(key, image));
            },
            _ => self.asks.missed(&key, now),
        }
    }

    // Why: the agent wrote to the document: what is kept of it and what
    // could not be drawn of it is dropped, and the next ask draws it again.
    pub fn forget(&mut self, document: &str) {
        self.kept.retain(|(k, _)| k.document != document);
        self.asks.forget(document);
    }

    // Why: how long until the host should look again: a retry falls due or
    // an ask runs out of time.
    #[must_use]
    pub fn wake_in(&self, now: Instant) -> Option<Duration> {
        self.asks.wake_in(now)
    }

    // Why: the wait to arm a wake for, none when one is already armed for
    // this moment or sooner, so a frame that asks again sets no second timer.
    pub fn arm(&mut self, now: Instant) -> Option<Duration> {
        let wait = self.asks.wake_in(now)?;
        let at = now + wait;
        if self.armed.is_some_and(|armed| armed > now && armed <= at) {
            return None;
        }
        self.armed = Some(at);
        Some(wait)
    }

    pub const fn woke(&mut self) {
        self.armed = None;
    }

    #[must_use]
    pub const fn flying(&self) -> usize {
        self.asks.flying()
    }
}

#[cfg(test)]
mod tests;
