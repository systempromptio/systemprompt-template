//! The routine proposal card in the conversation dock, driven by the desk.
//!
//! [`ProposalCards`] holds one card per request the harness's
//! [`ProposalDesk`] waits on; a press answers the desk at once and returns
//! the [`ProposalOutcome`] the host carries out: a store edit, a run to
//! start, the task settings to keep, or the credentials pane to open.

use std::collections::BTreeMap;

use systemprompt_routines::model::{ChatRequest, ChatRequestId, ChatRequestKind, RoutineId};
use systemprompt_routines::proposals::{
    DeskEvent, ProposalDesk, SETTINGS_CONFIRMED, cancelled_text, changed_text, created_text,
    deleted_text, started_text,
};
use systemprompt_routines::settings::TaskSettings;
use systemprompt_routines::store::LocalEdit;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::scheduled::proposals::{
    ProposalStage, RoutineProposal, RoutineProposalIntent,
};


use super::proposals_chat::{cloud_unavailable, enrich, lookup_answer};
use systemprompt_ui_views::transcript::RowRef;

use super::proposals_definition::definition_of;
use super::proposals_map::card_of;

/// What an answered card asks the host to do.
#[derive(Debug, Clone, PartialEq)]
pub enum ProposalOutcome {
    Edit(Box<LocalEdit>),
    Run(RoutineId),
    Settings(TaskSettings),
    Credentials,
}

/// The cards the dock draws, with the requests behind them.
#[derive(Debug, Default)]
pub struct ProposalCards {
    pub cards: Vec<RoutineProposal>,
    pub name: TextEdit,
    pub instructions: TextEdit,
    pub reason: TextEdit,
    requests: BTreeMap<ChatRequestId, ChatRequest>,
    locale: Locale,
}

impl ProposalCards {
    pub fn set_locale(&mut self, locale: Locale) {
        self.locale = locale;
        for card in &mut self.cards {
            card.locale = locale;
        }
    }

    // Why: a window that opens late reads what already waits.
    pub fn seed(&mut self, desk: &ProposalDesk) {
        for request in desk.pending().requests {
            self.heard(DeskEvent::Request(Box::new(request)));
        }
    }

    pub fn heard(&mut self, event: DeskEvent) {
        match event {
            DeskEvent::Request(request) => {
                if self.requests.contains_key(&request.id) {
                    return;
                }
                if let Some(mut card) = card_of(&request, self.locale) {
                    enrich(&mut card, &request);
                    self.cards.push(card);
                    self.requests.insert(request.id.clone(), *request);
                }
            },
            DeskEvent::Withdraw(gone) => {
                self.requests.remove(&gone.id);
                self.cards
                    .retain(|card| card.id.as_str() != gone.id.as_str());
            },
        }
    }

    // Why: a lookup the agent asks (the events a task can follow) has no
    // card: it is answered at once, before the tool gives up waiting.
    pub fn answer_lookup(desk: &ProposalDesk, event: &DeskEvent, locale: Locale) -> bool {
        let DeskEvent::Request(request) = event else {
            return false;
        };
        lookup_answer(request.kind, locale).is_some_and(|text| {
            desk.accept(request.id.clone(), text);
            true
        })
    }

    #[must_use]
    pub fn cloud_waiting(&self) -> bool {
        self.cards
            .iter()
            .any(|card| card.stage == ProposalStage::CloudWaiting)
    }

    // Why: Cloud answered: every card that waited on it can be decided.
    pub fn cloud_ready(&mut self) {
        for card in &mut self.cards {
            if card.stage == ProposalStage::CloudWaiting {
                card.stage = ProposalStage::Asking;
            }
        }
    }

    // Why: Cloud stayed out of reach: each waiting card gives up, saying why,
    // and the agent hears the reason instead of a silence.
    pub fn cloud_gone(&mut self, desk: &ProposalDesk) {
        let gone: Vec<RowRef> = self
            .cards
            .iter()
            .filter(|card| card.stage == ProposalStage::CloudWaiting)
            .map(|card| card.id.clone())
            .collect();
        for row in gone {
            if let Some(request) = self.take(&row) {
                desk.reject(request.id, cloud_unavailable(self.locale));
            }
            self.stage(&row, ProposalStage::CloudUnavailable);
        }
    }

    #[must_use]
    pub fn waiting(&self) -> Option<&RoutineProposal> {
        self.cards.iter().find(|card| {
            !matches!(
                card.stage,
                ProposalStage::Accepted
                    | ProposalStage::Rejected { .. }
                    | ProposalStage::CloudUnavailable
            )
        })
    }

    fn card(&mut self, row: &RowRef) -> Option<&mut RoutineProposal> {
        self.cards.iter_mut().find(|card| &card.id == row)
    }

    fn stage(&mut self, row: &RowRef, stage: ProposalStage) {
        if let Some(card) = self.card(row) {
            card.stage = stage;
        }
    }

    // Why: `fresh` names a routine the accepted proposal creates.
    pub fn on_intent(
        &mut self,
        desk: &ProposalDesk,
        intent: RoutineProposalIntent,
        (fresh, now): (RoutineId, i64),
    ) -> Option<ProposalOutcome> {
        match intent {
            RoutineProposalIntent::Accept(row) => self.accept(desk, &row, (fresh, now)),
            RoutineProposalIntent::Edit(row) => {
                let (name, text) = self
                    .card(&row)
                    .map(|c| (c.name.clone(), c.instructions.clone().unwrap_or_default()))
                    .unwrap_or_default();
                self.name = TextEdit::new(name);
                self.instructions = TextEdit::new(text);
                self.stage(&row, ProposalStage::Editing);
                None
            },
            RoutineProposalIntent::CancelEdit(row) | RoutineProposalIntent::CancelReject(row) => {
                self.stage(&row, ProposalStage::Asking);
                None
            },
            RoutineProposalIntent::OpenReject(row) => {
                self.reason = TextEdit::default();
                self.stage(&row, ProposalStage::Rejecting);
                None
            },
            RoutineProposalIntent::Reject { row, reason } => {
                self.reject(desk, &row, reason);
                None
            },
            RoutineProposalIntent::ToggleInput(row) => {
                if let Some(card) = self.card(&row) {
                    card.input_open = !card.input_open;
                }
                None
            },
            RoutineProposalIntent::OpenCredentials(_) => Some(ProposalOutcome::Credentials),
        }
    }

    fn reject(&mut self, desk: &ProposalDesk, row: &RowRef, reason: Option<String>) {
        let typed = Some(self.reason.text.trim().to_owned()).filter(|r| !r.is_empty());
        let reason = reason.or(typed);
        let Some(request) = self.take(row) else {
            return;
        };
        let mut text = cancelled_text(request.kind).to_owned();
        if let Some(why) = &reason {
            text = format!("{text} {why}");
        }
        desk.reject(request.id, text);
        self.stage(row, ProposalStage::Rejected { reason });
    }

    fn take(&mut self, row: &RowRef) -> Option<ChatRequest> {
        let id = ChatRequestId::try_new(row.as_str()).ok()?;
        self.requests.remove(&id)
    }

    fn accept(
        &mut self,
        desk: &ProposalDesk,
        row: &RowRef,
        (fresh, now): (RoutineId, i64),
    ) -> Option<ProposalOutcome> {
        let stage = self.card(row).map(|c| c.stage.clone())?;
        if stage == ProposalStage::CloudWaiting {
            return None;
        }
        let editing = stage == ProposalStage::Editing;
        let request = self.take(row)?;
        let edited = |field: &TextEdit| {
            Some(field.text.trim().to_owned()).filter(|t| editing && !t.is_empty())
        };
        let (name, text) = (edited(&self.name), edited(&self.instructions));
        let named = request.routine.clone().flatten();
        let routine = named.as_deref().and_then(|r| RoutineId::try_new(r).ok());
        let definition = request
            .proposal
            .clone()
            .flatten()
            .map(|p| definition_of(&p, (name, text), now));
        let shown = definition.as_ref().map(|d| d.name.clone()).or(named);
        let shown = shown.unwrap_or_default();
        let settings = request.settings.flatten().map(TaskSettings::accepted);
        let (outcome, answer) = match (request.kind, definition, routine) {
            (ChatRequestKind::Propose, Some(definition), _) => (
                Some(ProposalOutcome::Edit(Box::new(LocalEdit::Create {
                    id: fresh,
                    definition,
                }))),
                created_text(&shown),
            ),
            (ChatRequestKind::Update, Some(definition), Some(id)) => (
                Some(ProposalOutcome::Edit(Box::new(LocalEdit::Update {
                    id,
                    definition,
                }))),
                changed_text(&shown, &[]),
            ),
            (ChatRequestKind::Delete, _, Some(id)) => (
                Some(ProposalOutcome::Edit(Box::new(LocalEdit::Remove { id }))),
                deleted_text(&shown),
            ),
            (ChatRequestKind::Pause, _, Some(id)) => (
                Some(ProposalOutcome::Edit(Box::new(LocalEdit::Pause { id }))),
                changed_text(&shown, &[]),
            ),
            (ChatRequestKind::Resume, _, Some(id)) => (
                Some(ProposalOutcome::Edit(Box::new(LocalEdit::Resume { id }))),
                changed_text(&shown, &[]),
            ),
            (ChatRequestKind::Run, _, Some(id)) => {
                (Some(ProposalOutcome::Run(id)), started_text(&shown))
            },
            (ChatRequestKind::Settings, _, _) => (
                settings.map(ProposalOutcome::Settings),
                SETTINGS_CONFIRMED.to_owned(),
            ),
            _ => (None, created_text(&shown)),
        };
        desk.accept(request.id, answer);
        self.stage(row, ProposalStage::Accepted);
        outcome
    }
}
