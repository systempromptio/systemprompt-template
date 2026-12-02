//! A routines chat request as the dock's card, and a proposal as a routine.

use std::collections::BTreeMap;

use systemprompt_routines::model::{
    ChatProposal, ChatRepeat, ChatRequest, ChatRequestKind, RoutineDefinition, RoutineInstructions,
    RoutineSchedule,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::scheduled::proposals::{
    ProposalChange, ProposalField, ProposalKind, ProposalStage, ProposalValue, RoutineProposal,
};
use systemprompt_ui_views::transcript::RowRef;

// Why: what a proposal leaves unsaid runs where the device's clock says.
const ZONE: &str = "UTC";

#[must_use]
pub(super) const fn kind_of(kind: ChatRequestKind) -> Option<ProposalKind> {
    match kind {
        ChatRequestKind::Propose => Some(ProposalKind::Create),
        ChatRequestKind::Update | ChatRequestKind::Pause | ChatRequestKind::Resume => {
            Some(ProposalKind::Update)
        },
        ChatRequestKind::Delete => Some(ProposalKind::Delete),
        ChatRequestKind::Run => Some(ProposalKind::Run),
        ChatRequestKind::Settings => Some(ProposalKind::Settings),
        ChatRequestKind::List
        | ChatRequestKind::Running
        | ChatRequestKind::Events
        | ChatRequestKind::Get => None,
    }
}

fn text(field: ProposalField, value: &str) -> ProposalChange {
    ProposalChange {
        field,
        value: ProposalValue::Text(value.to_owned()),
        before: None,
    }
}

fn changes_of(proposal: &ChatProposal) -> Vec<ProposalChange> {
    let when = proposal
        .cron
        .as_ref()
        .and_then(Option::as_ref)
        .or_else(|| proposal.time.as_ref().and_then(Option::as_ref))
        .or_else(|| proposal.once.as_ref().and_then(Option::as_ref));
    let folder = proposal.folder.as_ref().and_then(Option::as_ref);
    let check = proposal.check.as_ref().and_then(Option::as_ref);
    [
        Some(text(ProposalField::Routine, &proposal.name)),
        when.map(|v| text(ProposalField::Schedule, v)),
        folder.map(|v| text(ProposalField::Folder, v)),
        check.map(|v| text(ProposalField::Check, v)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[must_use]
pub(super) fn card_of(request: &ChatRequest, locale: Locale) -> Option<RoutineProposal> {
    let kind = kind_of(request.kind)?;
    let proposal = request.proposal.clone().flatten();
    let named = request.routine.clone().flatten();
    let name = proposal
        .as_ref()
        .map(|p| p.name.clone())
        .or(named)
        .unwrap_or_default();
    Some(RoutineProposal {
        id: RowRef(request.id.as_str().to_owned()),
        kind,
        name,
        changes: proposal.as_ref().map(changes_of).unwrap_or_default(),
        instructions: proposal
            .as_ref()
            .and_then(|p| p.instructions.clone().flatten()),
        warnings: Vec::new(),
        missing: Vec::new(),
        input: String::new(),
        input_open: false,
        stage: ProposalStage::Asking,
        locale,
    })
}

fn schedule_of(proposal: &ChatProposal) -> Option<RoutineSchedule> {
    let cron = match proposal.repeat {
        ChatRepeat::Cron => proposal.cron.clone().flatten()?,
        ChatRepeat::Manual => return None,
        ChatRepeat::Daily | ChatRepeat::Weekdays | ChatRepeat::Weekly | ChatRepeat::Monthly => {
            let time = proposal.time.clone().flatten().unwrap_or_default();
            let (hour, minute) = time.split_once(':').unwrap_or(("9", "0"));
            let days = match proposal.repeat {
                ChatRepeat::Weekdays => "* * 1-5",
                ChatRepeat::Weekly => "* * 1",
                ChatRepeat::Monthly => "1 * *",
                _ => "* * *",
            };
            format!("{} {} {days}", minute.trim(), hour.trim())
        },
    };
    Some(RoutineSchedule {
        cron,
        timezone: proposal
            .timezone
            .clone()
            .flatten()
            .unwrap_or_else(|| ZONE.to_owned()),
        starts: None,
        ends: None,
        max: None,
    })
}

// Why: the name and instructions the person may have edited on the card
// win over the agent's; the rest of the proposal is not carried yet.
#[must_use]
pub(super) fn definition_of(
    proposal: &ChatProposal,
    name: Option<String>,
    instructions: Option<String>,
) -> RoutineDefinition {
    let text = instructions
        .or_else(|| proposal.instructions.clone().flatten())
        .unwrap_or_default();
    RoutineDefinition {
        name: name.unwrap_or_else(|| proposal.name.clone()),
        instructions: RoutineInstructions::Prompt { text },
        agent: None,
        model: None,
        schedule: schedule_of(proposal),
        enabled: true,
        options: BTreeMap::new(),
        template: None,
        once: None,
        event: None,
        check: None,
        retry: None,
        extra: BTreeMap::new(),
    }
}
