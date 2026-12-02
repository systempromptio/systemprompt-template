//! Every routine form intent on a key or in the command palette, in the
//! table shape the transcript's uses.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::intent::RoutineFormIntent;
use super::model::FormLocation;
use super::schedule::{IntervalUnit, RoutineTrigger};
use super::words::RoutineFormWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for RoutineFormIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn routine_form_bindings() -> Vec<Binding<RoutineFormIntent>> {
    routine_form_bindings_in(Locale::En)
}

#[must_use]
pub fn routine_form_bindings_in(locale: Locale) -> Vec<Binding<RoutineFormIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        chord(RoutineFormIntent::Save, "Mod+S"),
        palette(RoutineFormIntent::Save, say(W::CmdSave)),
        chord(RoutineFormIntent::Cancel, "Escape"),
        palette(RoutineFormIntent::Cancel, say(W::CmdCancel)),
        palette(RoutineFormIntent::ConfirmDiscard, say(W::CmdDiscard)),
        palette(RoutineFormIntent::KeepEditing, say(W::CmdKeep)),
        palette(
            RoutineFormIntent::SetTrigger(RoutineTrigger::Manual),
            say(W::CmdManual),
        ),
        palette(
            RoutineFormIntent::SetTrigger(RoutineTrigger::Daily),
            say(W::CmdDaily),
        ),
        palette(
            RoutineFormIntent::SetTrigger(RoutineTrigger::Cron),
            say(W::CmdCron),
        ),
        palette(
            RoutineFormIntent::SetTrigger(RoutineTrigger::Once),
            say(W::CmdOnce),
        ),
        palette(RoutineFormIntent::ToggleDay(1), say(W::CmdMonday)),
        palette(
            RoutineFormIntent::SetUnit(IntervalUnit::Hours),
            say(W::CmdHours),
        ),
        palette(RoutineFormIntent::OpenAgents(true), say(W::CmdAgents)),
        palette(RoutineFormIntent::PickAgent(None), say(W::CmdDefaultAgent)),
        palette(RoutineFormIntent::OpenModels(true), say(W::CmdModels)),
        palette(RoutineFormIntent::PickModel(None), say(W::CmdDefaultModel)),
        palette(RoutineFormIntent::SetZone("UTC".to_owned()), say(W::CmdUtc)),
        palette(
            RoutineFormIntent::SetLocation(FormLocation::Cloud),
            say(W::CmdCloud),
        ),
        palette(
            RoutineFormIntent::ToggleCredential(0),
            say(W::CmdFirstCredential),
        ),
        palette(RoutineFormIntent::ToggleEnabled, say(W::CmdActive)),
        palette(RoutineFormIntent::AddInput, say(W::CmdAddInput)),
        palette(RoutineFormIntent::RemoveInput(0), say(W::CmdRemoveInput)),
        palette(RoutineFormIntent::AddOutput, say(W::CmdAddOutput)),
        palette(RoutineFormIntent::RemoveOutput(0), say(W::CmdRemoveOutput)),
        palette(RoutineFormIntent::ManageCredentials, say(W::CmdManage)),
        palette(RoutineFormIntent::Retry, say(W::CmdRetry)),
    ]
}
