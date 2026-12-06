//! What a press or a key in the routine form asks for, how the form's
//! state moves with it, and what the host is asked to do.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::model::{FormLocation, FormPicker, IoRow, RoutineDraft, RoutineForm};
use super::options_intent::OptionIntent;
use super::schedule::{IntervalUnit, RoutineTrigger};
use super::validate::problems;

/// A change the person asks of the routine form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoutineFormIntent {
    SetTrigger(RoutineTrigger),
    ToggleDay(usize),
    SetUnit(IntervalUnit),
    OpenAgents(bool),
    PickAgent(Option<String>),
    OpenModels(bool),
    PickModel(Option<String>),
    SetZone(String),
    SetLocation(FormLocation),
    ToggleCredential(usize),
    ToggleEnabled,
    AddInput,
    RemoveInput(usize),
    AddOutput,
    RemoveOutput(usize),
    ManageCredentials,
    Option(OptionIntent),
    Save,
    Cancel,
    ConfirmDiscard,
    KeepEditing,
    Retry,
}

/// What the form asks the host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoutineFormRequest {
    Save(Box<RoutineDraft>),
    Close,
    ManageCredentials,
    Retry,
}

/// What a host does for the routine form: lend its state and carry out a
/// request.
pub trait RoutineFormHost: 'static {
    fn routine_form(&mut self) -> &mut RoutineForm;
    fn routine_form_request(&mut self, request: RoutineFormRequest);
}

// Why: one intent carried out: the form moves, and what it asks of the
// host goes to the host.
pub fn dispatch<S: RoutineFormHost>(s: &mut S, intent: RoutineFormIntent) {
    if let Some(request) = s.routine_form().update(intent) {
        s.routine_form_request(request);
    }
}

fn add_row(rows: &mut Vec<IoRow>, max: usize) {
    if max == 0 || rows.len() < max {
        rows.push(IoRow::default());
    }
}

fn remove_row(rows: &mut Vec<IoRow>, index: usize) {
    if index < rows.len() {
        rows.remove(index);
    }
}

impl RoutineForm {
    // Why: the change an intent makes, and the request it hands the host.
    pub fn update(&mut self, intent: RoutineFormIntent) -> Option<RoutineFormRequest> {
        if self.saving && !matches!(intent, RoutineFormIntent::Retry) {
            return None;
        }
        match intent {
            RoutineFormIntent::Save => return self.save(),
            RoutineFormIntent::Cancel => return self.cancel(),
            RoutineFormIntent::ConfirmDiscard => {
                self.discard_open = false;
                return Some(RoutineFormRequest::Close);
            },
            RoutineFormIntent::KeepEditing => self.discard_open = false,
            RoutineFormIntent::ManageCredentials => {
                return Some(RoutineFormRequest::ManageCredentials);
            },
            RoutineFormIntent::Retry => return Some(RoutineFormRequest::Retry),
            other => self.edit_field(other),
        }
        None
    }

    fn edit_field(&mut self, intent: RoutineFormIntent) {
        let max = self.choices.max_rows;
        match intent {
            RoutineFormIntent::SetTrigger(trigger) => self.trigger = trigger,
            RoutineFormIntent::ToggleDay(day) => {
                if let Some(on) = self.days.get_mut(day) {
                    *on = !*on;
                }
            },
            RoutineFormIntent::SetUnit(unit) => self.unit = unit,
            RoutineFormIntent::OpenAgents(open) => self.picker = open.then_some(FormPicker::Agents),
            RoutineFormIntent::PickAgent(id) => {
                self.agent = id;
                self.picker = None;
            },
            RoutineFormIntent::OpenModels(open) => self.picker = open.then_some(FormPicker::Models),
            RoutineFormIntent::PickModel(id) => {
                self.model = id;
                self.picker = None;
            },
            RoutineFormIntent::SetZone(zone) => {
                self.once.zone.clone_from(&zone);
                self.zone = zone;
                self.zone_picker.search = TextEdit::default();
            },
            RoutineFormIntent::SetLocation(location) => self.location = location,
            RoutineFormIntent::ToggleCredential(at) => {
                if let Some(c) = self.choices.credentials.get_mut(at) {
                    c.attached = !c.attached;
                }
            },
            RoutineFormIntent::ToggleEnabled => self.enabled = !self.enabled,
            RoutineFormIntent::AddInput => add_row(&mut self.inputs, max),
            RoutineFormIntent::RemoveInput(at) => remove_row(&mut self.inputs, at),
            RoutineFormIntent::AddOutput => add_row(&mut self.outputs, max),
            RoutineFormIntent::RemoveOutput(at) => remove_row(&mut self.outputs, at),
            RoutineFormIntent::Option(option) => self.update_option(option),
            _ => {},
        }
    }

    fn save(&mut self) -> Option<RoutineFormRequest> {
        if !self.can_save() {
            return None;
        }
        self.attempted = true;
        self.fault = None;
        if !problems(self).is_empty() {
            return None;
        }
        self.saving = true;
        Some(RoutineFormRequest::Save(Box::new(self.draft())))
    }

    fn cancel(&mut self) -> Option<RoutineFormRequest> {
        if self.picker.take().is_some() {
            return None;
        }
        if self.discard_open {
            return None;
        }
        if self.dirty() {
            self.discard_open = true;
            return None;
        }
        Some(RoutineFormRequest::Close)
    }

    // Why: a save goes only where the choices were read and are reachable.
    #[must_use]
    pub const fn can_save(&self) -> bool {
        matches!(self.load, super::model::FormLoad::Ready) && !self.saving
    }

    // Why: the host's answer to a save: done (what was saved is now what
    // the form opened with) or refused with the server's words.
    pub fn finish_save(&mut self, refused: Option<String>) {
        self.saving = false;
        if let Some(cause) = refused {
            self.fault = Some(cause);
        } else {
            self.fault = None;
            self.attempted = false;
            self.opened = self.draft();
        }
    }
}
