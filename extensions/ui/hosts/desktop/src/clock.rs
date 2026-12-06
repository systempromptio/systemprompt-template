//! The host's wall clock, which the tour host pins to one instant at
//! start so a label that reads the time draws the same on every run.

use std::sync::OnceLock;

use chrono::{DateTime, Utc};

static PINNED: OnceLock<DateTime<Utc>> = OnceLock::new();

pub fn pin(at: DateTime<Utc>) {
    PINNED.get_or_init(|| at);
}

pub fn now() -> DateTime<Utc> {
    PINNED.get().copied().unwrap_or_else(Utc::now)
}
