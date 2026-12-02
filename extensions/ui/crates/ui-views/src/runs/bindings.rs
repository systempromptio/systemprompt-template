//! Every run-page intent in the command palette, in the table shape the
//! transcript's uses. An intent on one agent or schedule takes the focused
//! row; picking an agent from the palette picks the first one listed.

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
    vec![
        palette(AgentsIntent::Choose, "Choose this agent"),
        palette(AgentsIntent::Refresh, "Reload the agents"),
    ]
}

#[must_use]
pub fn start_bindings() -> Vec<Binding<StartIntent>> {
    vec![
        palette(StartIntent::PickAgent(0), "Choose the first agent"),
        palette(StartIntent::Start, "Start the run"),
        palette(StartIntent::OpenStarted, "Open the run"),
    ]
}

#[must_use]
pub fn cancel_bindings() -> Vec<Binding<CancelIntent>> {
    vec![
        palette(CancelIntent::Keep, "Keep the run going"),
        palette(CancelIntent::Confirm, "Cancel the run"),
    ]
}

#[must_use]
pub fn schedules_bindings() -> Vec<Binding<SchedulesIntent>> {
    vec![
        palette(SchedulesIntent::Refresh, "Reload the schedules"),
        palette(SchedulesIntent::Pause, "Pause this schedule"),
        palette(SchedulesIntent::Resume, "Resume this schedule"),
        palette(SchedulesIntent::RunNow, "Run this schedule now"),
        palette(SchedulesIntent::OpenForm, "New schedule"),
        palette(SchedulesIntent::CloseForm, "Close the new schedule"),
        palette(SchedulesIntent::PickAgent(0), "Choose the first agent"),
        palette(SchedulesIntent::Create, "Create the schedule"),
    ]
}
