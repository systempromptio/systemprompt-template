//! Scheduled over the phone's client: which of the section's requests the
//! pinned `systemprompt-mobile` schedules surface carries out, as which
//! call, and which it cannot serve yet.
//!
//! [`route`] is the whole mapping, one arm per request. The surface at the
//! pinned core rev refreshes, creates, pauses, resumes and fires; a request
//! it has no call for is refused with the capability withheld, so serving
//! one later is that request's arm turned into a [`ScheduleCall`] and the
//! call's arm in [`act`]. Owed by core's `RunSchedules` before the edit,
//! delete and duplicate arms can be: an update and a delete call with their
//! outcome, and a schedule's stored prompt and workspace to open a form on.

use std::sync::Arc;

use systemprompt_identifiers::{AgentName, ScheduledJobId};
use systemprompt_mobile::{
    CreateScheduleRequest, MobileError, RunSchedules, ScheduleCadence, WorkspaceSource,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::form::{RoutineDraft, RoutineWhen};
use systemprompt_ui_sections::scheduled::{
    Asked, Capability, ScheduledProblem, ScheduledRequest, Ticket,
};

use super::Inner;

// Why: the instance evaluates every schedule's cron in UTC
// (`ScheduleCadence` in systemprompt-models) and takes no zone.
pub const ZONE: &str = "UTC";

/// One call on the client's schedules surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleCall {
    Create {
        name: String,
        agent: String,
        prompt: String,
        cron: String,
    },
    Pause(ScheduledJobId),
    Resume(ScheduledJobId),
    RunNow(ScheduledJobId),
}

/// The request a sent call answers, kept until the client reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Awaited {
    Edit { ticket: Ticket, id: ScheduledJobId },
    Save { ticket: Ticket },
    Run(ScheduledJobId),
}

/// Where one of the section's requests goes on the phone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    // Why: answered from the snapshot the phone holds.
    Read,
    Watch,
    Refresh,
    Detail(RowRef),
    Compose,
    // Why: the phone holds no credentials; the pane lists none.
    NoCredentials,
    Call(ScheduleCall, Awaited),
    Refused(Asked, ScheduledProblem),
}

#[must_use]
pub fn job_id(at: &RowRef) -> ScheduledJobId {
    ScheduledJobId::new(at.as_str())
}

#[must_use]
pub fn row_ref(id: &ScheduledJobId) -> RowRef {
    RowRef(id.to_string())
}

const fn withheld(asked: Asked, capability: Capability) -> Route {
    Route::Refused(asked, ScheduledProblem::Withheld { capability })
}

// Why: what a draft asks that a create on the instance cannot carry, the
// first of them named: it takes a name, an agent, a prompt and a cron in
// UTC, and starts active.
fn uncarried(draft: &RoutineDraft) -> Option<Capability> {
    let zoned = matches!(&draft.when, RoutineWhen::Cron { zone, .. } if zone != ZONE);
    if !matches!(draft.when, RoutineWhen::Cron { .. }) {
        Some(Capability::Unscheduled)
    } else if zoned {
        Some(Capability::TimeZone)
    } else if draft.model.is_some() {
        Some(Capability::Model)
    } else if !(draft.inputs.is_empty() && draft.outputs.is_empty()) {
        Some(Capability::Io)
    } else if !draft.credentials.is_empty() {
        Some(Capability::Credentials)
    } else if !draft.enabled {
        Some(Capability::StartPaused)
    } else {
        None
    }
}

fn create(ticket: Ticket, draft: RoutineDraft) -> Route {
    if let Some(capability) = uncarried(&draft) {
        return withheld(Asked::Edit(ticket), capability);
    }
    let (RoutineWhen::Cron { cron, .. }, Some(agent)) = (draft.when, draft.agent) else {
        return Route::Refused(Asked::Edit(ticket), ScheduledProblem::Invalid);
    };
    Route::Call(
        ScheduleCall::Create {
            name: draft.name,
            agent,
            prompt: draft.prompt,
            cron,
        },
        Awaited::Save { ticket },
    )
}

// Why: every request the section makes, and where the phone takes it.
#[must_use]
pub fn route(request: ScheduledRequest) -> Route {
    match request {
        ScheduledRequest::Read => Route::Read,
        ScheduledRequest::Watch => Route::Watch,
        ScheduledRequest::Sync => Route::Refresh,
        ScheduledRequest::Detail(at) => Route::Detail(at),
        ScheduledRequest::Compose(None) => Route::Compose,
        ScheduledRequest::Compose(Some(_)) => withheld(Asked::Compose, Capability::Edit),
        ScheduledRequest::SetEnabled { ticket, id, on } => {
            let id = job_id(&id);
            let call = if on {
                ScheduleCall::Resume(id.clone())
            } else {
                ScheduleCall::Pause(id.clone())
            };
            Route::Call(call, Awaited::Edit { ticket, id })
        },
        ScheduledRequest::Save {
            ticket,
            editing: None,
            draft,
        } => create(ticket, *draft),
        ScheduledRequest::Save { ticket, .. } => withheld(Asked::Edit(ticket), Capability::Edit),
        ScheduledRequest::Delete { ticket, .. } => {
            withheld(Asked::Edit(ticket), Capability::Delete)
        },
        ScheduledRequest::Duplicate { ticket, .. } => {
            withheld(Asked::Edit(ticket), Capability::Duplicate)
        },
        ScheduledRequest::MoveHere { ticket, .. } => {
            withheld(Asked::Edit(ticket), Capability::MoveHere)
        },
        ScheduledRequest::RunNow(at) => {
            let id = job_id(&at);
            Route::Call(ScheduleCall::RunNow(id.clone()), Awaited::Run(id))
        },
        ScheduledRequest::ShowRuns(_) | ScheduledRequest::OpenRun(_) => {
            withheld(Asked::Runs, Capability::Runs)
        },
        ScheduledRequest::Credentials => Route::NoCredentials,
        ScheduledRequest::SaveCredential { .. } => {
            withheld(Asked::SaveCredential, Capability::Credentials)
        },
        ScheduledRequest::Revoke(_) => withheld(Asked::Revoke, Capability::Credentials),
        ScheduledRequest::Grant { .. } => withheld(Asked::Grant, Capability::Credentials),
    }
}

fn schedules(inner: &Inner) -> Result<Arc<RunSchedules>, MobileError> {
    inner
        .surfaces()
        .schedules
        .clone()
        .ok_or(MobileError::NotFound)
}

pub(super) async fn act(inner: &Arc<Inner>, call: ScheduleCall) -> Result<(), MobileError> {
    let surface = schedules(inner)?;
    match call {
        ScheduleCall::Create {
            name,
            agent,
            prompt,
            cron,
        } => {
            let request = CreateScheduleRequest {
                name,
                agent: AgentName::try_new(agent).map_err(|_unparsable| MobileError::NotFound)?,
                prompt,
                workspace: WorkspaceSource::None,
                cadence: ScheduleCadence { cron },
            };
            surface.create(request).await
        },
        ScheduleCall::Pause(id) => surface.pause(id).await,
        ScheduleCall::Resume(id) => surface.resume(id).await,
        ScheduleCall::RunNow(id) => surface.run_now(id).await,
    }
}
