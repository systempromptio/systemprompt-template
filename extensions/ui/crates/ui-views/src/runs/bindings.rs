//! Every run-page intent in the command palette, in the table shape the
//! transcript's uses. An intent on one agent or schedule takes the focused
//! row; picking an agent from the palette picks the first one listed.

use systemprompt_ui_components::locale::Locale;

use super::strings::{RunWords as W, word};
use super::{AgentsIntent, CancelIntent, SchedulesIntent, StartIntent};
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for AgentsIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

impl IntoMake<Self> for StartIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

impl IntoMake<Self> for CancelIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

impl IntoMake<Self> for SchedulesIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn agents_bindings() -> Vec<Binding<AgentsIntent>> {
    agents_bindings_in(Locale::En)
}

#[must_use]
pub fn agents_bindings_in(locale: Locale) -> Vec<Binding<AgentsIntent>> {
    vec![
        palette(AgentsIntent::Choose, word(locale, W::CmdChooseAgent)),
        palette(AgentsIntent::Refresh, word(locale, W::CmdReloadAgents)),
    ]
}

#[must_use]
pub fn start_bindings() -> Vec<Binding<StartIntent>> {
    start_bindings_in(Locale::En)
}

#[must_use]
pub fn start_bindings_in(locale: Locale) -> Vec<Binding<StartIntent>> {
    vec![
        palette(StartIntent::PickAgent(0), word(locale, W::CmdFirstAgent)),
        palette(StartIntent::Start, word(locale, W::CmdStart)),
        palette(StartIntent::OpenStarted, word(locale, W::OpenRun)),
    ]
}

#[must_use]
pub fn cancel_bindings() -> Vec<Binding<CancelIntent>> {
    cancel_bindings_in(Locale::En)
}

#[must_use]
pub fn cancel_bindings_in(locale: Locale) -> Vec<Binding<CancelIntent>> {
    vec![
        palette(CancelIntent::Keep, word(locale, W::CmdKeep)),
        palette(CancelIntent::Confirm, word(locale, W::CancelTitle)),
    ]
}

#[must_use]
pub fn schedules_bindings() -> Vec<Binding<SchedulesIntent>> {
    schedules_bindings_in(Locale::En)
}

#[must_use]
pub fn schedules_bindings_in(locale: Locale) -> Vec<Binding<SchedulesIntent>> {
    let say = |key: W| word(locale, key);
    vec![
        palette(SchedulesIntent::Refresh, say(W::CmdReloadSchedules)),
        palette(SchedulesIntent::Pause, say(W::CmdPause)),
        palette(SchedulesIntent::Resume, say(W::CmdResume)),
        palette(SchedulesIntent::RunNow, say(W::CmdRunNow)),
        palette(SchedulesIntent::OpenForm, say(W::NewSchedule)),
        palette(SchedulesIntent::CloseForm, say(W::CmdCloseForm)),
        palette(SchedulesIntent::PickAgent(0), say(W::CmdFirstAgent)),
        palette(SchedulesIntent::Create, say(W::CmdCreate)),
    ]
}
