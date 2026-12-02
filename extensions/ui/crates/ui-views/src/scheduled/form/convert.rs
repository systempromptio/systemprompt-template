//! The form's fields read into a routine and a routine read back into them.

use chrono::{DateTime, Utc};
use systemprompt_ui_components::date_time::{DateTimeState, place, zone};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::model::{IoRow, RoutineDraft, RoutineForm, RoutineWhen};
use super::schedule::{PresetRead, RoutineTrigger, preset_cron, preset_of};

fn text(edit: &TextEdit) -> String {
    edit.text.trim().to_owned()
}

impl RoutineForm {
    pub(crate) fn preset(&self) -> PresetRead {
        PresetRead {
            trigger: self.trigger,
            time: text(&self.time),
            days: self.days,
            day: text(&self.day).parse().unwrap_or(0),
            every: text(&self.every).parse().unwrap_or(0),
            unit: self.unit,
        }
    }

    // Why: the cron the schedule fields write, or nothing for a routine
    // that does not repeat or one not written yet.
    pub(crate) fn cron_text(&self) -> Option<String> {
        match self.trigger {
            RoutineTrigger::Manual | RoutineTrigger::Once => None,
            RoutineTrigger::Cron => {
                let words: Vec<&str> = self.cron.text.split_whitespace().collect();
                (!words.is_empty()).then(|| words.join(" "))
            },
            _ => preset_cron(&self.preset()),
        }
    }

    // Why: the instant a one-time routine runs, its wall time read in its
    // zone; a time the clocks skip becomes the first real minute after.
    pub(crate) fn once_at(&self) -> Option<DateTime<Utc>> {
        let tz = zone(&self.zone)?;
        Some(place(self.once.wall, tz).instant().with_timezone(&Utc))
    }

    fn when(&self) -> RoutineWhen {
        let zone = self.zone.clone();
        match self.trigger {
            RoutineTrigger::Manual => RoutineWhen::Manual,
            RoutineTrigger::Once => RoutineWhen::Once {
                at: self.once_at().unwrap_or(self.now),
                zone,
            },
            _ => RoutineWhen::Cron {
                cron: self.cron_text().unwrap_or_default(),
                zone,
            },
        }
    }

    // Why: the routine the fields make; only as valid as `problems` says.
    #[must_use]
    pub fn draft(&self) -> RoutineDraft {
        let pick = |list: &[String], at: Option<usize>| at.and_then(|i| list.get(i)).cloned();
        let agents: Vec<String> = self.choices.agents.iter().map(|a| a.id.clone()).collect();
        RoutineDraft {
            name: text(&self.name),
            prompt: self.prompt.text.trim().to_owned(),
            agent: pick(&agents, self.agent),
            model: pick(&self.choices.models, self.model),
            when: self.when(),
            location: self.location,
            inputs: self
                .inputs
                .iter()
                .filter(|r| !text(&r.name).is_empty() || !r.value.text.is_empty())
                .map(|r| (text(&r.name), r.value.text.clone()))
                .collect(),
            outputs: self
                .outputs
                .iter()
                .map(|r| text(&r.name))
                .filter(|n| !n.is_empty())
                .collect(),
            credentials: self
                .choices
                .credentials
                .iter()
                .filter(|c| c.attached)
                .map(|c| c.name.clone())
                .collect(),
            enabled: self.enabled,
        }
    }

    pub(crate) fn read(&mut self, draft: &RoutineDraft) {
        self.name = TextEdit::new(&draft.name);
        self.prompt = TextEdit::new(&draft.prompt);
        self.agent = draft
            .agent
            .as_ref()
            .and_then(|id| self.choices.agents.iter().position(|a| &a.id == id));
        self.model = draft
            .model
            .as_ref()
            .and_then(|m| self.choices.models.iter().position(|c| c == m));
        self.location = draft.location;
        self.inputs = draft.inputs.iter().map(|(n, v)| IoRow::of(n, v)).collect();
        self.outputs = draft.outputs.iter().map(|n| IoRow::of(n, "")).collect();
        for credential in &mut self.choices.credentials {
            credential.attached = draft.credentials.contains(&credential.name);
        }
        self.enabled = draft.enabled;
        self.read_when(&draft.when);
    }

    fn read_when(&mut self, when: &RoutineWhen) {
        match when {
            RoutineWhen::Manual => self.trigger = RoutineTrigger::Manual,
            RoutineWhen::Once { at, zone: name } => {
                self.zone.clone_from(name);
                self.trigger = RoutineTrigger::Once;
                let wall = zone(name)
                    .map_or_else(|| at.naive_utc(), |tz| at.with_timezone(&tz).naive_local());
                self.once = DateTimeState::new(wall, name.clone());
            },
            RoutineWhen::Cron { cron, zone: name } => {
                self.zone.clone_from(name);
                self.once.zone.clone_from(name);
                let read = preset_of(cron, &self.preset());
                self.trigger = read.trigger;
                self.time = TextEdit::new(&read.time);
                self.days = read.days;
                self.day = TextEdit::new(read.day.to_string());
                self.every = TextEdit::new(read.every.to_string());
                self.unit = read.unit;
                self.cron = TextEdit::new(cron);
            },
        }
    }
}
