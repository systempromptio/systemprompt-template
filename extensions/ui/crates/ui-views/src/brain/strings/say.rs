//! The Brain's sentences built from its catalogue: failures and their way
//! forward, decisions, counts and the lines that carry a source or a time.

use systemprompt_screens::brain::{BrainFailure, Decision};
use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};

use super::BrainWords as W;
use crate::brain::model::{BrainLayout, FactOrigin};

#[must_use]
pub(crate) fn failure(locale: Locale, failure: BrainFailure) -> &'static str {
    let key = match failure {
        BrainFailure::NoInstance => W::FailNoInstance,
        BrainFailure::Unconfirmed => W::FailUnconfirmed,
        BrainFailure::Disabled => W::FailDisabled,
        BrainFailure::NotFound => W::FailNotFound,
        BrainFailure::Forbidden => W::FailForbidden,
        BrainFailure::Tombstoned => W::FailTombstoned,
        BrainFailure::Conflict => W::FailConflict,
        BrainFailure::Invalid => W::FailInvalid,
        BrainFailure::SignedOut => W::FailSignedOut,
        BrainFailure::RateLimited => W::FailRateLimited,
        BrainFailure::Unreachable => W::FailUnreachable,
        BrainFailure::Unexpected => W::FailUnexpected,
    };
    key.text(locale)
}

// Why: the way forward for a failure; only the ones worth retrying say so.
#[must_use]
pub(crate) fn next(locale: Locale, failure: BrainFailure) -> &'static str {
    let key = match failure {
        BrainFailure::SignedOut => W::NextSignedOut,
        BrainFailure::Forbidden => W::NextDenied,
        BrainFailure::NotFound | BrainFailure::Tombstoned => W::NextRefresh,
        BrainFailure::Conflict => W::NextConflict,
        BrainFailure::Disabled | BrainFailure::NoInstance => W::NextTurnOn,
        BrainFailure::Invalid => W::NextInvalid,
        BrainFailure::Unconfirmed
        | BrainFailure::RateLimited
        | BrainFailure::Unreachable
        | BrainFailure::Unexpected => W::NextMoment,
    };
    key.text(locale)
}

#[must_use]
pub(crate) fn decision(locale: Locale, decision: Decision) -> &'static str {
    match decision {
        Decision::Approve => W::Accept.text(locale),
        Decision::Reject => W::Reject.text(locale),
    }
}

#[must_use]
pub(crate) fn deciding(locale: Locale, decision: Decision) -> &'static str {
    match decision {
        Decision::Approve => W::Accepting.text(locale),
        Decision::Reject => W::Rejecting.text(locale),
    }
}

#[must_use]
pub(crate) fn decided(locale: Locale, decision: Decision) -> &'static str {
    match decision {
        Decision::Approve => W::Approved.text(locale),
        Decision::Reject => W::Rejected.text(locale),
    }
}

#[must_use]
pub(crate) fn pending(locale: Locale, n: usize) -> String {
    let n = u64::try_from(n).unwrap_or(u64::MAX);
    Plural::new(W::PendingOne, W::PendingOther).say(locale, n, &[])
}

#[must_use]
pub(crate) fn from(locale: Locale, source: &str, ago: &str) -> String {
    W::From.say(locale, &[("source", source), ("ago", ago)])
}

#[must_use]
pub(crate) fn saved(locale: Locale, when: &str) -> String {
    W::Saved.say(locale, &[("when", when)])
}

#[must_use]
pub(crate) fn invalid_search(locale: Locale, cause: &str) -> String {
    W::InvalidSearch.say(locale, &[("cause", cause)])
}

// Why: a fact row's meta line: its kind, where it came from in words, and
// when; its subject key and ids stay in the fact's detail.
#[must_use]
pub(crate) fn fact_meta(locale: Locale, kind: &str, source: &str, when: &str) -> String {
    W::FactMeta.say(
        locale,
        &[("kind", kind), ("source", source), ("when", when)],
    )
}

#[must_use]
pub(crate) fn description(locale: Locale, pinned: bool, status: &str, meta: &str) -> String {
    let key = if pinned {
        W::PinnedDescription
    } else {
        W::FactDescription
    };
    key.say(locale, &[("status", status), ("meta", meta)])
}

#[must_use]
pub(crate) fn timeline_label(locale: Locale, change: &str, by: &str, when: &str) -> String {
    W::TimelineLabel.say(locale, &[("change", change), ("by", by), ("when", when)])
}

#[must_use]
pub(crate) fn named(locale: Locale, what: &str, name: &str) -> String {
    W::Named.say(locale, &[("what", what), ("name", name)])
}

#[must_use]
pub(crate) fn layout(locale: Locale, layout: BrainLayout) -> &'static str {
    match layout {
        BrainLayout::Cards => W::Cards.text(locale),
        BrainLayout::Graph => W::Graph.text(locale),
    }
}

// Why: the host builds a fact's source before it takes a language, so this
// says it in English until it passes one.
#[must_use]
pub fn origin(origin: &FactOrigin) -> String {
    origin_in(Locale::En, origin)
}

fn origin_in(locale: Locale, origin: &FactOrigin) -> String {
    let key = match origin {
        FactOrigin::Entered => W::Entered,
        FactOrigin::Session => W::FromSession,
        FactOrigin::Document => W::FromDocument,
        FactOrigin::Comment => W::FromComment,
        FactOrigin::Run => W::FromRun,
        FactOrigin::Aggregate => W::AcrossSessions,
        FactOrigin::External(system) => {
            return W::FromSystem.say(locale, &[("system", system)]);
        },
    };
    key.text(locale).to_owned()
}
