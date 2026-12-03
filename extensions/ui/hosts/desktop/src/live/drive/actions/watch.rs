//! How often the open folder and document are read again.
//!
//! Every 5 minutes,
//! every 20 s while a window watches the Drive, every 3 minutes while it does
//! and the stream tells every change, and at once on a hint or when the
//! window comes to the front, not more than once every 5 s (`DynWork` D10).
//!
//! A read that fails keeps what was shown and waits twice as long before the
//! next, up to the 5 minutes; one that answers goes back to the cadence.

use std::time::{Duration, Instant};

pub const IDLE: Duration = Duration::from_secs(300);
pub const WATCHED: Duration = Duration::from_secs(20);
pub const PUSHED: Duration = Duration::from_secs(180);
pub const FOCUS_GAP: Duration = Duration::from_secs(5);
// Why: a timer armed at zero would spin through the window's thread; no
// wait is ever shorter than this.
pub const LEAST_WAIT: Duration = Duration::from_secs(1);

/// The watch's cadence and the reads it has under way.
#[derive(Debug, Clone, Copy, Default)]
pub struct DriveWatch {
    pub watchers: u32,
    pub pushed: bool,
    pub failures: u32,
    pub last_read: Option<Instant>,
    pub reading: bool,
    // Why: a hint that came while a read was under way makes one more read
    // once it answers, never more than one.
    pub again: bool,
}

impl DriveWatch {
    pub const fn watch(&mut self) {
        self.watchers = self.watchers.saturating_add(1);
    }

    pub const fn unwatch(&mut self) {
        self.watchers = self.watchers.saturating_sub(1);
    }

    #[must_use]
    pub fn cadence(&self) -> Duration {
        let base = match (self.watchers, self.pushed) {
            (0, _) => IDLE,
            (_, true) => PUSHED,
            (_, false) => WATCHED,
        };
        let backoff = base.saturating_mul(1u32 << self.failures.min(8));
        backoff.min(IDLE.max(base))
    }

    #[must_use]
    pub fn due(&self, now: Instant) -> bool {
        !self.reading
            && self
                .last_read
                .is_none_or(|last| now.duration_since(last) >= self.cadence())
    }

    // Why: a read under way settles the cadence when it answers, so the
    // timer waits a whole cadence rather than asking again at once.
    #[must_use]
    pub fn wait(&self, now: Instant) -> Duration {
        let left = match (self.reading, self.last_read) {
            (true, _) => self.cadence(),
            (false, None) => Duration::ZERO,
            (false, Some(last)) => self.cadence().saturating_sub(now.duration_since(last)),
        };
        left.max(LEAST_WAIT)
    }

    pub const fn began(&mut self) {
        self.reading = true;
        self.again = false;
    }

    // Why: returns whether a hint heard meanwhile asks for one more read now.
    pub const fn answered(&mut self, ok: bool, now: Instant) -> bool {
        self.reading = false;
        self.last_read = Some(now);
        self.failures = if ok {
            0
        } else {
            self.failures.saturating_add(1)
        };
        let again = self.again;
        self.again = false;
        again
    }

    pub const fn hinted(&mut self) -> bool {
        if self.reading {
            self.again = true;
            return false;
        }
        true
    }

    #[must_use]
    pub fn focused(&self, now: Instant) -> bool {
        !self.reading
            && self
                .last_read
                .is_none_or(|last| now.duration_since(last) >= FOCUS_GAP)
    }
}
