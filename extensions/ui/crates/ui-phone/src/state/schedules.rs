//! What the schedule controls do: pause, resume or run one now, and the
//! create form opened, filled and sent. A change is drawn in flight from
//! the instance's snapshot, never as done before the instance says so.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::{Intent, PhoneState};
use crate::model::{Cadence, NewSchedule, ScheduleForm};
use crate::platform::HapticKind;

fn typed(edit: &TextEdit) -> Option<String> {
    let text = edit.text.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_owned())
    }
}

impl PhoneState {
    pub fn pause_schedule(&mut self, id: String) {
        self.send(Intent::PauseSchedule(id));
    }

    pub fn resume_schedule(&mut self, id: String) {
        self.send(Intent::ResumeSchedule(id));
    }

    pub fn run_schedule(&mut self, id: String) {
        self.platform.haptic(HapticKind::Commit);
        self.send(Intent::RunSchedule(id));
    }

    pub const fn open_schedule_form(&mut self) {
        self.schedule_form.open = true;
    }

    pub fn close_schedule_form(&mut self) {
        self.schedule_form = ScheduleForm::default();
    }

    pub fn choose_schedule_agent(&mut self, agent: String) {
        self.schedule_form.agent = Some(agent);
    }

    pub const fn choose_cadence(&mut self, cadence: Cadence) {
        self.schedule_form.cadence = cadence;
    }

    /// The agent a new schedule runs: the one chosen, else the first the
    /// instance offers.
    #[must_use]
    pub fn schedule_agent(&self) -> Option<String> {
        self.schedule_form
            .agent
            .clone()
            .filter(|agent| self.chat.agents.contains(agent))
            .or_else(|| self.chat.agents.first().cloned())
    }

    /// Whether the form holds a name, a prompt and an agent.
    #[must_use]
    pub fn schedule_ready(&self) -> bool {
        typed(&self.schedule_form.name).is_some()
            && typed(&self.schedule_form.prompt).is_some()
            && self.schedule_agent().is_some()
    }

    /// Sends the form. It stays open with what was typed until the
    /// instance has saved the schedule, so a refused one loses nothing.
    pub fn create_schedule(&mut self) {
        let form = &self.schedule_form;
        let (Some(name), Some(prompt), Some(agent)) = (
            typed(&form.name),
            typed(&form.prompt),
            self.schedule_agent(),
        ) else {
            return;
        };
        let cron = form.cadence.cron().to_owned();
        self.platform.haptic(HapticKind::Commit);
        self.send(Intent::CreateSchedule(NewSchedule {
            name,
            agent,
            prompt,
            cron,
        }));
    }
}
