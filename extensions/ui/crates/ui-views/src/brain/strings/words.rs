//! The Brain's names for states, reasons, tabs and audiences.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::BrainWords as W;
use crate::brain::model::{
    BrainTab, DisputeReason, FactState, ProposalEffect, RecallAudience, Withheld,
};

#[must_use]
pub(crate) fn status(locale: Locale, state: FactState) -> &'static str {
    let key = match state {
        FactState::Candidate => W::StatusCandidate,
        FactState::Proposed => W::StatusProposed,
        FactState::Confirmed => W::StatusConfirmed,
        FactState::Disputed => W::StatusDisputed,
        FactState::Stale => W::StatusStale,
        FactState::Superseded => W::StatusSuperseded,
        FactState::Retired => W::StatusRetired,
    };
    key.text(locale)
}

#[must_use]
pub(crate) fn withheld(locale: Locale, reason: Withheld) -> &'static str {
    let key = match reason {
        Withheld::Scope => W::WithheldScope,
        Withheld::Source => W::WithheldSource,
        Withheld::AgentCapped => W::WithheldAgentCapped,
        Withheld::Stale => W::WithheldStale,
        Withheld::ReviewDue => W::WithheldReviewDue,
        Withheld::Disputed => W::WithheldDisputed,
        Withheld::Quota => W::WithheldQuota,
        Withheld::MaxFacts => W::WithheldMaxFacts,
        Withheld::Budget => W::WithheldBudget,
        Withheld::LowScore => W::WithheldLowScore,
        Withheld::ContextCap => W::WithheldContextCap,
        Withheld::UnknownName => W::WithheldUnknownName,
        Withheld::NoSignal => W::WithheldNoSignal,
        Withheld::Unavailable => W::WithheldUnavailable,
    };
    key.text(locale)
}

#[must_use]
pub(crate) fn why_withheld(locale: Locale, reason: Withheld) -> String {
    W::WhyWithheld.say(locale, &[("reason", withheld(locale, reason))])
}

#[must_use]
pub(crate) fn reason(locale: Locale, reason: DisputeReason) -> &'static str {
    let key = match reason {
        DisputeReason::Wrong => W::ReasonWrong,
        DisputeReason::Outdated => W::ReasonOutdated,
        DisputeReason::NotOurs => W::ReasonNotOurs,
    };
    key.text(locale)
}

#[must_use]
pub(crate) fn tab(locale: Locale, tab: BrainTab) -> &'static str {
    let key = match tab {
        BrainTab::Overview => W::TabOverview,
        BrainTab::Facts => W::Facts,
        BrainTab::Graph => W::Graph,
        BrainTab::Activity => W::TabActivity,
        BrainTab::Review => W::TabReview,
    };
    key.text(locale)
}

#[must_use]
pub(crate) fn audience(locale: Locale, audience: RecallAudience) -> &'static str {
    match audience {
        RecallAudience::Mine => W::Mine.text(locale),
        RecallAudience::Everyone => W::Everyone.text(locale),
    }
}

#[must_use]
pub(crate) fn accepting(locale: Locale, change: ProposalEffect) -> &'static str {
    match change {
        ProposalEffect::ConfigDiff => W::AcceptConfig.text(locale),
        ProposalEffect::FactActions => W::AcceptFacts.text(locale),
    }
}

#[must_use]
pub(crate) fn terms(locale: Locale) -> [&'static str; 6] {
    [
        W::TermBase,
        W::TermSubject,
        W::TermWorkflow,
        W::TermRecency,
        W::TermUsage,
        W::TermTotal,
    ]
    .map(|key| key.text(locale))
}

#[must_use]
pub(crate) fn recall_line(locale: Locale, client: &str, session: &str) -> String {
    W::RecallLine.say(locale, &[("client", client), ("session", session)])
}

#[must_use]
pub(crate) fn recall_counts(locale: Locale, injected: usize, withheld: usize) -> String {
    let (given, held) = (
        super::figures::count(locale, injected),
        super::figures::count(locale, withheld),
    );
    W::RecallCounts.say(locale, &[("injected", &given), ("withheld", &held)])
}
