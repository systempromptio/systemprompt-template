//! The schedules: rows with their cadence in words, the next run and the
//! pause, and the form that creates one.

use chrono::{DateTime, Utc};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::ListPhase;

/// One schedule as the list shows it. `paused` says why it does not fire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleRow {
    pub id: String,
    pub name: String,
    pub agent: String,
    pub cadence: String,
    pub next_at: Option<DateTime<Utc>>,
    pub paused: Option<String>,
    pub changing: bool,
}

/// The schedules list: what the last change did, a create in flight, and a
/// refusal in a sentence.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SchedulesModel {
    pub phase: ListPhase,
    pub rows: Vec<ScheduleRow>,
    pub creating: bool,
    pub fault: Option<String>,
    pub started: Option<String>,
}

impl SchedulesModel {
    #[must_use]
    pub fn row(&self, id: &str) -> Option<&ScheduleRow> {
        self.rows.iter().find(|row| row.id == id)
    }
}

/// A schedule the form asks the instance to create.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSchedule {
    pub name: String,
    pub agent: String,
    pub prompt: String,
    pub cron: String,
}

/// When a new schedule fires, as the form offers it. Every cadence is a
/// cron expression in the dialect of core's scheduler (seconds first),
/// evaluated in UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cadence {
    Hourly,
    #[default]
    Daily,
    Weekdays,
    Weekly,
}

impl Cadence {
    pub const ALL: [Self; 4] = [Self::Hourly, Self::Daily, Self::Weekdays, Self::Weekly];

    #[must_use]
    pub const fn cron(self) -> &'static str {
        match self {
            Self::Hourly => "0 0 * * * *",
            Self::Daily => "0 0 9 * * *",
            Self::Weekdays => "0 0 9 * * 1-5",
            Self::Weekly => "0 0 9 * * 1",
        }
    }

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Hourly => "cadence-hourly",
            Self::Daily => "cadence-daily",
            Self::Weekdays => "cadence-weekdays",
            Self::Weekly => "cadence-weekly",
        }
    }
}

/// The create form: open or not, what is typed, and what is chosen. No
/// agent chosen means the first one offered.
#[derive(Debug, Clone)]
pub struct ScheduleForm {
    pub open: bool,
    pub name: TextEdit,
    pub prompt: TextEdit,
    pub agent: Option<String>,
    pub cadence: Cadence,
}

impl Default for ScheduleForm {
    fn default() -> Self {
        Self {
            open: false,
            name: TextEdit::new(""),
            prompt: TextEdit::new(""),
            agent: None,
            cadence: Cadence::default(),
        }
    }
}
