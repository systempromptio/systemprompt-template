//! A freshness badge: when an artifact's data was read, and a control to
//! read it again.
//!
//! The line says "Data from 09:26" and, when the data is out of date, being
//! read again, or could not be, says so beside the time. The refresh control
//! is always drawn; it is disabled while a read is running and where the
//! host cannot read live data.

mod strings;
mod view;

use strings::FreshnessWords;

use crate::locale::{Catalogue, Locale};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fresh {
    Never,
    Fresh,
    Stale,
    Refreshing,
    Failed,
    Withheld,
}

#[derive(Debug)]
pub struct FreshnessBadge {
    pub key: String,
    pub state: Fresh,
    pub at: Option<String>,
    pub reason: Option<String>,
}

impl FreshnessBadge {
    pub fn new(key: impl Into<String>, state: Fresh) -> Self {
        Self {
            key: key.into(),
            state,
            at: None,
            reason: None,
        }
    }

    // Why: the time as it is shown, already formatted in the person's locale.
    #[must_use]
    pub fn at(mut self, shown_time: impl Into<String>) -> Self {
        self.at = Some(shown_time.into());
        self
    }

    // Why: why a read failed, one line, shown under the badge.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    #[must_use]
    pub fn line(&self, locale: Locale) -> String {
        let time = self.at.as_deref().filter(|shown| !shown.trim().is_empty());
        let (plain, timed) = match self.state {
            Fresh::Never => return FreshnessWords::Never.text(locale).to_owned(),
            Fresh::Withheld => return FreshnessWords::Withheld.text(locale).to_owned(),
            Fresh::Fresh => (FreshnessWords::Never, FreshnessWords::DataFrom),
            Fresh::Stale => (FreshnessWords::Stale, FreshnessWords::StaleFrom),
            Fresh::Refreshing => (FreshnessWords::Refreshing, FreshnessWords::RefreshingFrom),
            Fresh::Failed => (FreshnessWords::Failed, FreshnessWords::FailedFrom),
        };
        match time {
            Some(time) => timed.say(locale, &[("time", time)]),
            None => plain.text(locale).to_owned(),
        }
    }

    // Why: the control reads again, so it has nothing to do while a read is
    // running or where there is nothing to read.
    #[must_use]
    pub const fn can_refresh(&self) -> bool {
        !matches!(self.state, Fresh::Refreshing | Fresh::Withheld)
    }
}
