//! The Schedules destination's asks carried out on the library's
//! schedules: read them, create one, and pause, resume or fire one now.

use std::sync::Arc;

use systemprompt_mobile_app::core::{
    CreateScheduleRequest, RunSchedules, ScheduleCadence, ScheduledJobId, WorkspaceSource,
};
use systemprompt_ui_views::phone::runs::RunsAsk;

use crate::runs_feed::{agent, run};

fn schedule(id: String) -> Option<ScheduledJobId> {
    ScheduledJobId::try_new(id)
        .inspect_err(|error| eprintln!("systemprompt-ui: not a schedule: {error}"))
        .ok()
}

/// Carries out one of the schedule asks; any other ask is the run list's.
pub fn call_schedules(schedules: &Arc<RunSchedules>, ask: RunsAsk) {
    let schedules = Arc::clone(schedules);
    match ask {
        RunsAsk::RefreshSchedules => run(
            "read the schedules",
            async move { schedules.refresh().await },
        ),
        RunsAsk::CreateSchedule {
            name,
            agent: who,
            prompt,
            cron,
        } => {
            let Some(agent) = agent(who) else {
                return;
            };
            let request = CreateScheduleRequest {
                name,
                agent,
                prompt,
                workspace: WorkspaceSource::None,
                cadence: ScheduleCadence { cron },
            };
            run("create a schedule", async move {
                schedules.create(request).await
            });
        },
        RunsAsk::Pause(id) => {
            if let Some(id) = schedule(id) {
                run("pause a schedule", async move { schedules.pause(id).await });
            }
        },
        RunsAsk::Resume(id) => {
            if let Some(id) = schedule(id) {
                run(
                    "resume a schedule",
                    async move { schedules.resume(id).await },
                );
            }
        },
        RunsAsk::RunNow(id) => {
            if let Some(id) = schedule(id) {
                run(
                    "run a schedule now",
                    async move { schedules.run_now(id).await },
                );
            }
        },
        other => eprintln!("systemprompt-ui: {other:?} is not a schedule ask"),
    }
}
