//! Running the schedule intents against the library's schedules: pause,
//! resume, fire one now, and create one from the form.

use std::sync::Arc;

use systemprompt_identifiers::{AgentName, ScheduledJobId};
use systemprompt_mobile::MobileError;
use systemprompt_models::sessions::{CreateScheduleRequest, ScheduleCadence, WorkspaceSource};

use super::Inner;
use super::act::{id, surface};
use crate::state::Intent;

pub(super) async fn run(inner: &Arc<Inner>, intent: Intent) -> Result<(), MobileError> {
    match intent {
        Intent::PauseSchedule(schedule) => {
            let schedule = id(ScheduledJobId::try_new(schedule))?;
            surface(inner, |s| s.schedules.as_ref())?
                .pause(schedule)
                .await
        },
        Intent::ResumeSchedule(schedule) => {
            let schedule = id(ScheduledJobId::try_new(schedule))?;
            surface(inner, |s| s.schedules.as_ref())?
                .resume(schedule)
                .await
        },
        Intent::RunSchedule(schedule) => {
            let schedule = id(ScheduledJobId::try_new(schedule))?;
            surface(inner, |s| s.schedules.as_ref())?
                .run_now(schedule)
                .await
        },
        Intent::CreateSchedule(new) => {
            let request = CreateScheduleRequest {
                name: new.name,
                agent: id(AgentName::try_new(new.agent))?,
                prompt: new.prompt,
                workspace: WorkspaceSource::None,
                cadence: ScheduleCadence { cron: new.cron },
            };
            surface(inner, |s| s.schedules.as_ref())?
                .create(request)
                .await
        },
        _ => Ok(()),
    }
}
