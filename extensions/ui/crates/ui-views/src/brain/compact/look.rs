//! How a fact reads on a card: its status in words beside a toned dot, its
//! age, and the words for what changed it and what may be done to it.

use chrono::{DateTime, Utc};
use systemprompt_models::session::time::ago;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::brain::{
    Audience, FactAct, FactChange, FactStatus, Origin, ProposalKind, ProposalState, ScopeMoveLine,
};

use super::words::BrainCards as W;
use crate::governance::ago_in;

pub(super) fn when(locale: Locale, at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    ago_in(locale, ago(at, now))
}

#[must_use]
pub const fn status_words(status: FactStatus) -> W {
    match status {
        FactStatus::Candidate => W::Candidate,
        FactStatus::Proposed => W::Proposed,
        FactStatus::Confirmed => W::Confirmed,
        FactStatus::Disputed => W::Disputed,
        FactStatus::Stale => W::Stale,
        FactStatus::Superseded => W::Superseded,
        FactStatus::Retired => W::Retired,
    }
}

#[must_use]
pub const fn status_tone(status: FactStatus) -> Tone {
    match status {
        FactStatus::Confirmed => Tone::Success,
        FactStatus::Candidate | FactStatus::Proposed => Tone::Info,
        FactStatus::Stale => Tone::Warning,
        FactStatus::Disputed => Tone::Danger,
        FactStatus::Superseded | FactStatus::Retired => Tone::Neutral,
    }
}

// Why: a status's key names it in English whatever the language, so the
// host and the tests find its choice by one name.
#[must_use]
pub const fn status_key(status: FactStatus) -> &'static str {
    match status {
        FactStatus::Candidate => "candidate",
        FactStatus::Proposed => "proposed",
        FactStatus::Confirmed => "confirmed",
        FactStatus::Disputed => "disputed",
        FactStatus::Stale => "stale",
        FactStatus::Superseded => "superseded",
        FactStatus::Retired => "retired",
    }
}

// Why: another system is named as the instance names it.
pub(super) fn origin_words(origin: &Origin, l: Locale) -> &str {
    let key = match origin {
        Origin::External(system) => return system,
        Origin::Entered => W::FromPerson,
        Origin::Document => W::FromDocument,
        Origin::Comment => W::FromComment,
        Origin::Session => W::FromSession,
        Origin::Run => W::FromRun,
        Origin::Aggregate => W::FromMany,
    };
    key.text(l)
}

pub(super) const fn change_words(change: FactChange) -> W {
    match change {
        FactChange::Created => W::ChangeCreated,
        FactChange::Revised => W::ChangeRevised,
        FactChange::Merged => W::ChangeMerged,
        FactChange::FieldsEdited => W::ChangeFieldsEdited,
        FactChange::Confirmed => W::ChangeConfirmed,
        FactChange::Disputed => W::ChangeDisputed,
        FactChange::DisputeResolved => W::ChangeDisputeResolved,
        FactChange::Staled => W::ChangeStaled,
        FactChange::Superseded => W::ChangeSuperseded,
        FactChange::Retracted => W::ChangeRetracted,
        FactChange::Pinned => W::ChangePinned,
        FactChange::Unpinned => W::ChangeUnpinned,
        FactChange::ReviewDue => W::ChangeReviewDue,
        FactChange::Expired => W::ChangeExpired,
        FactChange::Rescoped => W::ChangeRescoped,
    }
}

fn audience_words(side: Option<&Audience>, l: Locale) -> String {
    match side {
        None => W::AudienceHidden.text(l).to_owned(),
        Some(Audience::Org) => W::AudienceOrg.text(l).to_owned(),
        Some(Audience::Person(key)) => W::AudiencePerson.say(l, &[("key", key)]),
        Some(Audience::Project(key)) => W::AudienceProject.say(l, &[("key", key)]),
        Some(Audience::Group(key)) => W::AudienceGroup.say(l, &[("key", key)]),
    }
}

pub(super) fn moved_words(moved: &ScopeMoveLine, l: Locale) -> String {
    let from = audience_words(moved.from.as_ref(), l);
    let to = audience_words(moved.to.as_ref(), l);
    W::MovedBetween.say(l, &[("from", &from), ("to", &to)])
}

pub(super) const fn act_words(act: FactAct) -> W {
    match act {
        FactAct::Confirm => W::Confirm,
        FactAct::Dispute => W::Dispute,
        FactAct::Retract => W::Retract,
        FactAct::Pin => W::Pin,
        FactAct::Unpin => W::Unpin,
    }
}

pub(super) const fn act_key(act: FactAct) -> &'static str {
    match act {
        FactAct::Confirm => "brain-act-confirm",
        FactAct::Dispute => "brain-act-dispute",
        FactAct::Retract => "brain-act-retract",
        FactAct::Pin => "brain-act-pin",
        FactAct::Unpin => "brain-act-unpin",
    }
}

pub(super) const fn proposal_kind(kind: ProposalKind) -> W {
    match kind {
        ProposalKind::Settings => W::KindSettings,
        ProposalKind::Facts => W::KindFacts,
    }
}

pub(super) const fn proposal_state(state: ProposalState) -> (W, Tone) {
    match state {
        ProposalState::Open => (W::Waiting, Tone::Warning),
        ProposalState::Approved => (W::Approved, Tone::Success),
        ProposalState::Rejected => (W::Rejected, Tone::Neutral),
    }
}

// Why: a state is a toned dot beside its word in the meta ink, which keeps
// its contrast on a card in either scheme where a toned pill's small label
// does not.
pub(super) fn toned(t: &Tokens, key: String, (words, tone): (&str, Tone), size: SizeClass) -> El {
    let dot = StatusDot::new(format!("{key}-dot"), tone, words).build(t);
    row()
        .key(key)
        .gap(t.layout.space.xs)
        .center_y()
        .a11y_hidden()
        .child(dot.a11y_hidden())
        .child(typography::meta(t, size, words).a11y_hidden())
}

pub(super) fn mark(t: &Tokens, key: String, status: FactStatus, l: Locale, size: SizeClass) -> El {
    let look = (status_words(status).text(l), status_tone(status));
    toned(t, key, look, size)
}
