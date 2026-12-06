//! Scheduled over the phone's client: which of the section's requests the
//! pinned `systemprompt-mobile` schedules surface carries out, as which
//! call, and which it cannot serve yet.
//!
//! [`route`] is the whole mapping, one arm per request. The surface
//! refreshes, creates, updates, deletes, opens, pauses, resumes and fires;
//! a request it has no call for is refused with the capability withheld, so
//! serving one later is that request's arm turned into a [`ScheduleCall`]
//! and the call's arm in [`act`]. An edit and a duplicate first open the
//! schedule, since only that read holds its prompt; the form is then built
//! on what the client reports opened.

use std::sync::Arc;

use systemprompt_identifiers::{AgentName, ScheduledJobId};
use systemprompt_mobile::{
    CreateScheduleRequest, MobileError, RunSchedules, ScheduleCadence, WorkspaceSource,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::form::{RoutineDraft, RoutineWhen};
use systemprompt_ui_sections::scheduled::{
    ScheduledAsked, ScheduledCapability, ScheduledProblem, ScheduledRequest, Ticket,
};

use super::Inner;

// Why: the instance evaluates every schedule's cron in UTC
// (`ScheduleCadence` in systemprompt-models) and takes no zone.
pub const ZONE: &str = "UTC";

/// What a create or an update sends: what the schedule runs and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleBody {
    pub name: String,
    pub agent: String,
    pub prompt: String,
    pub cron: String,
}

/// One call on the client's schedules surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleCall {
    Create(ScheduleBody),
    // Why: replaces what the schedule runs and when; its workspace and
    // whether it is paused are kept.
    Update(ScheduledJobId, ScheduleBody),
    Delete(ScheduledJobId),
    // Why: reads one schedule with its prompt into the client's snapshot.
    Open(ScheduledJobId),
    Close,
    Pause(ScheduledJobId),
    Resume(ScheduledJobId),
    RunNow(ScheduledJobId),
}

/// What a schedule is opened for: its own form, or a new schedule's form
/// filled from it under the name the section gave the copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Purpose {
    Edit,
    Duplicate { ticket: Ticket, name: String },
}

/// The request a sent call answers, kept until the client reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Awaited {
    Edit {
        ticket: Ticket,
        id: ScheduledJobId,
    },
    Save {
        ticket: Ticket,
    },
    // Why: `enabled` is what the form's switch said; an update keeps the
    // pause, so the phone follows it with a pause or a resume when they
    // differ.
    Update {
        ticket: Ticket,
        id: ScheduledJobId,
        enabled: bool,
    },
    Open {
        id: ScheduledJobId,
        purpose: Purpose,
    },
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
    Refused(ScheduledAsked, ScheduledProblem),
}

#[must_use]
pub fn job_id(at: &RowRef) -> ScheduledJobId {
    ScheduledJobId::new(at.as_str())
}

#[must_use]
pub fn row_ref(id: &ScheduledJobId) -> RowRef {
    RowRef(id.to_string())
}

const fn withheld(asked: ScheduledAsked, capability: ScheduledCapability) -> Route {
    Route::Refused(asked, ScheduledProblem::Withheld { capability })
}

// Why: what a draft asks that the instance cannot carry, the first of them
// named: a schedule is a name, an agent, a prompt and a cron in UTC, and a
// new one starts active.
fn uncarried(draft: &RoutineDraft, creating: bool) -> Option<ScheduledCapability> {
    let zoned = matches!(&draft.when, RoutineWhen::Cron { zone, .. } if zone != ZONE);
    if !matches!(draft.when, RoutineWhen::Cron { .. }) {
        Some(ScheduledCapability::Unscheduled)
    } else if zoned {
        Some(ScheduledCapability::TimeZone)
    } else if draft.model.is_some() {
        Some(ScheduledCapability::Model)
    } else if !(draft.inputs.is_empty() && draft.outputs.is_empty()) {
        Some(ScheduledCapability::Io)
    } else if !draft.credentials.is_empty() {
        Some(ScheduledCapability::Credentials)
    } else if creating && !draft.enabled {
        Some(ScheduledCapability::StartPaused)
    } else {
        None
    }
}

fn save(ticket: Ticket, editing: Option<&RowRef>, draft: RoutineDraft) -> Route {
    if let Some(capability) = uncarried(&draft, editing.is_none()) {
        return withheld(ScheduledAsked::Edit(ticket), capability);
    }
    let enabled = draft.enabled;
    let (RoutineWhen::Cron { cron, .. }, Some(agent)) = (draft.when, draft.agent) else {
        return Route::Refused(ScheduledAsked::Edit(ticket), ScheduledProblem::Invalid);
    };
    let body = ScheduleBody {
        name: draft.name,
        agent,
        prompt: draft.prompt,
        cron,
    };
    match editing.map(job_id) {
        None => Route::Call(ScheduleCall::Create(body), Awaited::Save { ticket }),
        Some(id) => Route::Call(
            ScheduleCall::Update(id.clone(), body),
            Awaited::Update {
                ticket,
                id,
                enabled,
            },
        ),
    }
}

fn open(at: &RowRef, purpose: Purpose) -> Route {
    let id = job_id(at);
    Route::Call(
        ScheduleCall::Open(id.clone()),
        Awaited::Open { id, purpose },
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
        ScheduledRequest::Compose(Some(at)) => open(&at, Purpose::Edit),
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
            editing,
            draft,
        } => save(ticket, editing.as_ref(), *draft),
        ScheduledRequest::Delete { ticket, id } => {
            let id = job_id(&id);
            Route::Call(
                ScheduleCall::Delete(id.clone()),
                Awaited::Edit { ticket, id },
            )
        },
        ScheduledRequest::Duplicate { ticket, id, name } => {
            open(&id, Purpose::Duplicate { ticket, name })
        },
        ScheduledRequest::MoveHere { ticket, .. } => {
            withheld(ScheduledAsked::Edit(ticket), ScheduledCapability::MoveHere)
        },
        ScheduledRequest::RunNow(at) => {
            let id = job_id(&at);
            Route::Call(ScheduleCall::RunNow(id.clone()), Awaited::Run(id))
        },
        ScheduledRequest::ShowRuns(_) | ScheduledRequest::OpenRun(_) => {
            withheld(ScheduledAsked::Runs, ScheduledCapability::Runs)
        },
        ScheduledRequest::Credentials => Route::NoCredentials,
        ScheduledRequest::SaveCredential { .. } => withheld(
            ScheduledAsked::SaveCredential,
            ScheduledCapability::Credentials,
        ),
        ScheduledRequest::Revoke(_) => {
            withheld(ScheduledAsked::Revoke, ScheduledCapability::Credentials)
        },
        ScheduledRequest::Grant { .. } => {
            withheld(ScheduledAsked::Grant, ScheduledCapability::Credentials)
        },
    }
}

fn schedules(inner: &Inner) -> Result<Arc<RunSchedules>, MobileError> {
    inner
        .surfaces()
        .schedules
        .clone()
        .ok_or(MobileError::NotFound)
}

// Why: the workspace an update keeps is the one the client last listed for
// the schedule; a new schedule made on the phone has none.
fn request(
    body: ScheduleBody,
    workspace: WorkspaceSource,
) -> Result<CreateScheduleRequest, MobileError> {
    Ok(CreateScheduleRequest {
        name: body.name,
        agent: AgentName::try_new(body.agent).map_err(|_unparsable| MobileError::NotFound)?,
        prompt: body.prompt,
        workspace,
        cadence: ScheduleCadence { cron: body.cron },
    })
}

fn workspace_of(
    surface: &RunSchedules,
    id: &ScheduledJobId,
) -> Result<WorkspaceSource, MobileError> {
    surface
        .state()
        .schedules
        .into_iter()
        .find(|summary| &summary.id == id)
        .map(|summary| summary.workspace)
        .ok_or(MobileError::NotFound)
}

pub(super) async fn act(inner: &Arc<Inner>, call: ScheduleCall) -> Result<(), MobileError> {
    let surface = schedules(inner)?;
    match call {
        ScheduleCall::Create(body) => surface.create(request(body, WorkspaceSource::None)?).await,
        ScheduleCall::Update(id, body) => {
            let workspace = workspace_of(&surface, &id)?;
            surface.update(id, request(body, workspace)?).await
        },
        ScheduleCall::Delete(id) => surface.delete(id).await,
        ScheduleCall::Open(id) => surface.open(id).await,
        ScheduleCall::Close => surface.close_schedule().await,
        ScheduleCall::Pause(id) => surface.pause(id).await,
        ScheduleCall::Resume(id) => surface.resume(id).await,
        ScheduleCall::RunNow(id) => surface.run_now(id).await,
    }
}
