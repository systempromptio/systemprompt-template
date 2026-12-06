//! The routine form's state.
//!
//! The routine form's state: what the person edits, the choices the host
//! lends (agents, models, zones, credentials, the cloud's availability),
//! and where the form stands (loading, saving, asking to discard).

use chrono::{DateTime, NaiveDateTime, Utc};
use systemprompt_ui_components::date_time::DateTimeState;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_components::zone_picker::ZoneState;

use super::convert::wall_in;
use super::options::{DraftOptions, FormOptions, OptionChoices};
use super::schedule::{IntervalUnit, RoutineTrigger, zone_names};
use crate::scheduled::credentials::{CredentialHealth, CredentialKind};
use crate::scheduled::model::PageChrome;

/// Whether the form makes a routine or edits one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FormMode {
    #[default]
    Create,
    Edit,
}

/// Where the form's choices stand: read, being read, or not readable.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum FormLoad {
    #[default]
    Loading,
    Ready,
    Offline,
    Refused {
        reason: String,
    },
    Failed {
        cause: String,
    },
}

/// Where a routine runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FormLocation {
    #[default]
    Local,
    Cloud,
}

/// Whether the cloud farm can run a routine now, and why not.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CloudFarm {
    #[default]
    Checking,
    Available,
    Unavailable {
        reason: String,
    },
}

/// Which of the form's lists is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormPicker {
    Agents,
    Models,
}

/// An agent the routine can run with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormAgent {
    pub id: String,
    pub name: String,
}

/// A credential the person holds, as the form attaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormCredential {
    pub name: String,
    pub kind: CredentialKind,
    pub health: CredentialHealth,
    pub attached: bool,
}

/// One row of inputs (a name and its value) or outputs (a name alone).
#[derive(Debug, Clone, Default)]
pub struct IoRow {
    pub name: TextEdit,
    pub value: TextEdit,
}

impl IoRow {
    #[must_use]
    pub fn of(name: &str, value: &str) -> Self {
        Self {
            name: TextEdit::new(name),
            value: TextEdit::new(value),
        }
    }
}

/// When a routine runs, as the host hands an existing one in and as a save
/// hands it out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RoutineWhen {
    #[default]
    Manual,
    Cron {
        cron: String,
        zone: String,
    },
    Once {
        at: DateTime<Utc>,
        zone: String,
    },
}

/// A routine as the form reads it in and writes it out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RoutineDraft {
    pub name: String,
    pub prompt: String,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub when: RoutineWhen,
    pub location: FormLocation,
    pub inputs: Vec<(String, String)>,
    pub outputs: Vec<String>,
    pub credentials: Vec<String>,
    pub enabled: bool,
    pub options: DraftOptions,
}

/// The choices the host lends a form as it opens.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FormChoices {
    pub agents: Vec<FormAgent>,
    pub agent_required: bool,
    pub models: Vec<String>,
    pub credentials: Vec<FormCredential>,
    pub cloud: CloudFarm,
    pub max_rows: usize,
    pub options: OptionChoices,
}

/// The routine form: every field the person edits and where the form stands.
#[derive(Debug, Clone)]
pub struct RoutineForm {
    pub locale: Locale,
    pub chrome: PageChrome,
    pub mode: FormMode,
    pub load: FormLoad,
    pub name: TextEdit,
    pub prompt: TextEdit,
    pub time: TextEdit,
    pub cron: TextEdit,
    pub every: TextEdit,
    pub day: TextEdit,
    pub trigger: RoutineTrigger,
    pub days: [bool; 7],
    pub unit: IntervalUnit,
    pub zone: String,
    pub zones: Vec<&'static str>,
    pub zone_picker: ZoneState,
    pub once: DateTimeState,
    pub choices: FormChoices,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub picker: Option<FormPicker>,
    pub location: FormLocation,
    pub inputs: Vec<IoRow>,
    pub outputs: Vec<IoRow>,
    pub enabled: bool,
    pub options: FormOptions,
    pub attempted: bool,
    pub saving: bool,
    pub fault: Option<String>,
    pub discard_open: bool,
    pub now: DateTime<Utc>,
    pub opened: RoutineDraft,
}

// Why: minutes a new routine starts at past nine, none on the hour nor a
// round five, so default schedules do not all fire together.
const SPREAD: [u8; 12] = [1, 2, 3, 4, 6, 7, 8, 9, 11, 12, 13, 14];

impl RoutineForm {
    // Why: a new routine, manual and enabled, at a default minute the host
    // picks with `spread` (any number), in the person's zone.
    #[must_use]
    pub fn create(choices: FormChoices, zone: &str, now: DateTime<Utc>, spread: usize) -> Self {
        let minute = SPREAD[spread % SPREAD.len()];
        let mut form = Self::blank(choices, zone, now, wall_in(zone, now));
        form.time = TextEdit::new(format!("09:{minute:02}"));
        form.opened = form.draft();
        form
    }

    // Why: an existing routine read back into the form, field for field.
    #[must_use]
    pub fn edit(
        draft: &RoutineDraft,
        choices: FormChoices,
        zone: &str,
        now: DateTime<Utc>,
    ) -> Self {
        let mut form = Self::blank(choices, zone, now, wall_in(zone, now));
        form.mode = FormMode::Edit;
        form.read(draft);
        form.opened = form.draft();
        form
    }

    fn blank(choices: FormChoices, zone: &str, now: DateTime<Utc>, wall: NaiveDateTime) -> Self {
        let options = FormOptions::new(&choices.options);
        Self {
            locale: Locale::En,
            chrome: PageChrome::InPage,
            mode: FormMode::Create,
            load: FormLoad::Ready,
            name: TextEdit::default(),
            prompt: TextEdit::default(),
            time: TextEdit::new("09:07"),
            cron: TextEdit::default(),
            every: TextEdit::new("15"),
            day: TextEdit::new("1"),
            trigger: RoutineTrigger::Manual,
            days: [false, true, false, false, false, false, false],
            unit: IntervalUnit::Minutes,
            zone: zone.to_owned(),
            zones: zone_names(),
            zone_picker: ZoneState::default(),
            once: DateTimeState::new(wall, zone),
            choices,
            agent: None,
            model: None,
            picker: None,
            location: FormLocation::Local,
            inputs: Vec::new(),
            outputs: Vec::new(),
            enabled: true,
            options,
            attempted: false,
            saving: false,
            fault: None,
            discard_open: false,
            now,
            opened: RoutineDraft::default(),
        }
    }

    // Why: the person changed something since the form opened; closing
    // then asks first.
    #[must_use]
    pub fn dirty(&self) -> bool {
        self.draft() != self.opened
    }
}
