//! The routine form, to create a routine or edit one.
//!
//! As `DynWork` draws it: name and instructions, agent and model, the schedule
//! editor (presets, a cadence, a cron checked as it is typed with its next five
//! runs in the chosen zone, one moment, the zone searched over every IANA
//! zone), where it runs, its inputs, outputs and credentials, and whether it is
//! active; validated as the routine schema and the server define it, with
//! dirty, saving and discard states. The host maps core's routine types onto
//! [`RoutineDraft`] and [`FormChoices`]; nothing here reads core.

mod bindings;
mod draw;
mod options_words;
mod words;

use systemprompt_ui_sections::scheduled::form::{
    fields, intent, model, options, options_intent, options_validate, schedule, validate,
};

pub use bindings::routine_form_bindings_in;
pub use draw::{ROUTINE_FORM_KEY, ROUTINE_PAGE_KEY, routine_form};
pub use fields::{BackendField, FieldChoice, FieldKind, FieldValue};
pub use intent::{RoutineFormHost, RoutineFormIntent, RoutineFormRequest, dispatch};
pub use model::{
    CloudFarm, FormAgent, FormChoices, FormCredential, FormLoad, FormLocation, FormMode,
    FormPicker, IoRow, RoutineDraft, RoutineForm, RoutineWhen,
};
pub use options::{
    CloudSize, ConnectorRow, DraftConnector, DraftOptions, DraftRetry, FolderAsk, FormOptions,
    Notify, OptionChoices, Permission, VariableRow,
};
pub use options_intent::OptionIntent;
pub use options_validate::{OptionField, OptionProblem, option_problems};
pub use schedule::{
    CronFault, IntervalUnit, PresetRead, RoutineTrigger, cadence_cron, clock, cron_fault,
    on_the_hour, preset_cron, preset_of, upcoming, zone_names,
};
pub use validate::{FormProblem, RoutineFormField, problems, schedule_problem, shown};
