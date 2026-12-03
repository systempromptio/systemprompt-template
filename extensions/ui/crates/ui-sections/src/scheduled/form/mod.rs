//! The routine form's state and rules.
//!
//! The routine form's state and rules: what the person edits, the schedule
//! read and written as a cron, what a save needs, and how the form moves with
//! each intent. The views draw it; a host lends its choices.

pub mod convert;
pub mod intent;
pub mod model;
pub mod schedule;
pub mod validate;

pub use intent::{RoutineFormHost, RoutineFormIntent, RoutineFormRequest, dispatch};
pub use model::{
    CloudFarm, FormAgent, FormChoices, FormCredential, FormLoad, FormLocation, FormMode,
    FormPicker, IoRow, RoutineDraft, RoutineForm, RoutineWhen,
};
pub use schedule::{
    CronFault, IntervalUnit, PresetRead, RoutineTrigger, cadence_cron, clock, cron_fault,
    on_the_hour, preset_cron, preset_of, upcoming, zone_names,
};
pub use validate::{FormProblem, RoutineFormField, problems, schedule_problem, shown};
