//! The schedules that start runs: their rows, what the last change to one
//! did, and the form that creates one.

use chrono::{DateTime, Utc};
use systemprompt_identifiers::{ContextId, ScheduledJobId};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::ListPhase;

/// One schedule as its row shows it. `cadence` is the cron expression and
/// `every` the same in words; `paused` says why it is paused; `changing` is
/// a pause, resume or fire of it in flight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleRow {
    pub id: ScheduledJobId,
    pub name: String,
    pub agent: String,
    pub cadence: String,
    pub every: String,
    pub paused: Option<String>,
    pub next_at: Option<DateTime<Utc>>,
    pub last_at: Option<DateTime<Utc>>,
    pub changing: bool,
}

/// What the last change to a schedule came to, in words. A refusal with
/// `create` set refused a new schedule, and its form says so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleNote {
    Saved { name: String },
    Fired { name: String, run: ContextId },
    Refused { why: String, create: bool },
}

/// The schedules page; `creating` is a create in flight.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SchedulesModel {
    pub phase: ListPhase,
    pub rows: Vec<ScheduleRow>,
    pub note: Option<ScheduleNote>,
    pub creating: bool,
}

impl SchedulesModel {
    #[must_use]
    pub fn row(&self, id: &ScheduledJobId) -> Option<&ScheduleRow> {
        self.rows.iter().find(|row| row.id == *id)
    }
}

/// The form that creates a schedule, as typed, kept while its page is
/// backed out of. `sent` holds from the press until the instance answers;
/// a saved create clears the form.
#[derive(Clone)]
pub struct ScheduleDraft {
    pub agent: Option<String>,
    pub name: TextEdit,
    pub prompt: TextEdit,
    pub cron: TextEdit,
    pub sent: bool,
}

impl Default for ScheduleDraft {
    fn default() -> Self {
        Self {
            agent: None,
            name: TextEdit::new(""),
            prompt: TextEdit::new(""),
            cron: TextEdit::new(""),
            sent: false,
        }
    }
}

impl std::fmt::Debug for ScheduleDraft {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScheduleDraft")
            .field("agent", &self.agent)
            .field("name", &self.name.text)
            .field("cron", &self.cron.text)
            .field("sent", &self.sent)
            .finish_non_exhaustive()
    }
}
