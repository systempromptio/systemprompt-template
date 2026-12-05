//! How a decision reads on a card: the day it falls under, its age, its
//! outcome in words beside a toned dot, and the filter's words.

use chrono::{DateTime, Utc};
use systemprompt_models::session::time::ago;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::governance::{DecisionFilter, DecisionRow, Outcome};

use super::words::CardWords as W;
use crate::governance::ago_in;

/// The day a decision is listed under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Day {
    Today,
    Yesterday,
    Earlier,
}

impl Day {
    #[must_use]
    pub const fn words(self) -> W {
        match self {
            Self::Today => W::Today,
            Self::Yesterday => W::Yesterday,
            Self::Earlier => W::Earlier,
        }
    }

    // Why: the group's key names its day in English whatever the language,
    // so the host and the tests find it by one name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Yesterday => "yesterday",
            Self::Earlier => "earlier",
        }
    }
}

pub(super) fn day_of(at: DateTime<Utc>, now: DateTime<Utc>) -> Day {
    match (now.date_naive() - at.date_naive()).num_days() {
        i64::MIN..=0 => Day::Today,
        1 => Day::Yesterday,
        _ => Day::Earlier,
    }
}

pub(super) fn when(locale: Locale, at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    ago_in(locale, ago(at, now))
}

#[must_use]
pub const fn outcome_words(outcome: Outcome) -> W {
    match outcome {
        Outcome::Allowed => W::Allowed,
        Outcome::Warned => W::Warned,
        Outcome::Asked => W::Asked,
        Outcome::Denied => W::Denied,
        Outcome::Pending => W::Pending,
    }
}

#[must_use]
pub const fn outcome_tone(outcome: Outcome) -> Tone {
    match outcome {
        Outcome::Allowed => Tone::Success,
        Outcome::Warned | Outcome::Asked | Outcome::Pending => Tone::Warning,
        Outcome::Denied => Tone::Danger,
    }
}

#[must_use]
pub const fn filter_words(filter: DecisionFilter) -> W {
    match filter {
        DecisionFilter::All | DecisionFilter::Session => W::FilterAll,
        DecisionFilter::Allowed => W::FilterAllowed,
        DecisionFilter::Denied => W::FilterDenied,
    }
}

// Why: a filter's key names it in English whatever the language.
#[must_use]
pub const fn filter_key(filter: DecisionFilter) -> &'static str {
    match filter {
        DecisionFilter::All | DecisionFilter::Session => "all",
        DecisionFilter::Allowed => "allowed",
        DecisionFilter::Denied => "denied",
    }
}

// Why: the outcome is a toned dot beside its word in the meta ink, which
// keeps its contrast on a card in either scheme where a toned pill's small
// label does not.
pub(super) fn mark(t: &Tokens, key: String, outcome: Outcome, l: Locale, size: SizeClass) -> El {
    let words = outcome_words(outcome).text(l);
    let dot = StatusDot::new(format!("{key}-dot"), outcome_tone(outcome), words).build(t);
    row()
        .key(key)
        .gap(t.layout.space.xs)
        .center_y()
        .a11y_hidden()
        .child(dot.a11y_hidden())
        .child(typography::meta(t, size, words).a11y_hidden())
}

// Why: the call in one line: the tool, and what it acted on when it names it.
pub(super) fn call(d: &DecisionRow) -> String {
    if d.subject.is_empty() {
        d.tool.clone()
    } else {
        format!("{} {}", d.tool, d.subject)
    }
}
