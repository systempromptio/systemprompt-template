//! What a chat's routine request adds to its card beyond the fields every
//! card shows: the background setting as before and after, a command, a
//! check, an event and a retry (the first three marked as not carried out on
//! this computer yet, since core's runner runs prompts only and follows no
//! event), a Cloud proposal waiting on Cloud access, and the lookups the
//! window answers at once.

use systemprompt_routines::model::{ChatProposal, ChatRequest, ChatRequestKind, ChatWhere};
use systemprompt_ui_views::scheduled::proposals::{
    ProposalChange, ProposalField, ProposalStage, ProposalValue, ProposalWarning, RoutineProposal,
};

use super::proposals_definition::whole;

// Why: what the agent hears when Cloud stays out of reach, so it offers
// this computer instead of proposing to Cloud again.
pub(super) const CLOUD_UNAVAILABLE: &str = "Cloud is not available to this account right now, so the task was not created. Offer to create it on this computer instead, or ask the user to try again later.";

// Why: core's routines carry no list of events a task can follow and no
// runner follows one, so the honest answer is that there are none.
const NO_EVENTS: &str = "No events can be followed here: no connected server offers an event a task can follow. Do not propose an event task; propose a schedule or a one-time task instead.";

#[must_use]
pub(super) const fn lookup_answer(kind: ChatRequestKind) -> Option<&'static str> {
    match kind {
        ChatRequestKind::Events => Some(NO_EVENTS),
        _ => None,
    }
}

fn some<T: Clone>(value: Option<&Option<T>>) -> Option<T> {
    value.and_then(Option::as_ref).cloned()
}

const fn change(
    field: ProposalField,
    value: ProposalValue,
    before: Option<ProposalValue>,
) -> ProposalChange {
    ProposalChange {
        field,
        value,
        before,
    }
}

// Why: a run-side field this computer does not carry out reads as withheld,
// never as if it would happen; on Cloud the farm carries it out.
const fn run_side(field: ProposalField, text: String, cloud: bool) -> ProposalChange {
    let value = if cloud {
        ProposalValue::Text(text)
    } else {
        ProposalValue::Withheld(text)
    };
    change(field, value, None)
}

fn proposal_rows(card: &mut RoutineProposal, proposal: &ChatProposal) {
    let cloud = some(proposal.r#where.as_ref()) == Some(ChatWhere::Farm);
    card.changes.retain(|c| c.field != ProposalField::Check);
    if let Some(command) = some(proposal.command.as_ref()) {
        card.changes
            .push(run_side(ProposalField::Command, command, cloud));
        card.warnings.push(ProposalWarning::Command);
    }
    if let Some(check) = some(proposal.check.as_ref()) {
        card.changes
            .push(run_side(ProposalField::Check, check, cloud));
    }
    if let Some(event) = some(proposal.event.as_ref()) {
        let said = format!("{}: {}", event.server, event.event);
        card.changes.push(change(
            ProposalField::Event,
            ProposalValue::Withheld(said),
            None,
        ));
    }
    let retry =
        some(proposal.retry.as_ref()).and_then(|r| Some((whole(&r.attempts)?, whole(&r.minutes)?)));
    if let Some((attempts, minutes)) = retry {
        let value = ProposalValue::Retry { attempts, minutes };
        card.changes.push(change(ProposalField::Retry, value, None));
    }
    if cloud {
        card.stage = ProposalStage::CloudWaiting;
    }
}

pub(super) fn enrich(card: &mut RoutineProposal, request: &ChatRequest) {
    if let Some(settings) = some(request.settings.as_ref()) {
        card.changes.push(change(
            ProposalField::Background,
            ProposalValue::Switch(settings.background),
            Some(ProposalValue::Switch(settings.before)),
        ));
    }
    if let Some(proposal) = some(request.proposal.as_ref()) {
        proposal_rows(card, &proposal);
    }
}
