//! What the Scheduled destination asks the routines extension to do, what
//! comes back, and the one place each is carried out.
//!
//! Every write goes through the local store (`RoutinesHandle::edit`), which
//! queues it for the instance in the same write, so an edit made offline is
//! kept and sent by the next sync pass. Cloud runs and credentials go through
//! the applied instance's farm client.

use std::time::Duration;

use systemprompt_device::accounts::Accounts;
use systemprompt_device_members::routines::farm::{
    CredentialSave, CredentialSaveError, FarmError, FarmLaunch,
};
use systemprompt_device_members::routines::{RoutinesHandle, RoutinesHandleError};
use systemprompt_routines::RoutinesError;
use systemprompt_routines::model::{DeviceId, RoutineCredential, RoutineId};
use systemprompt_routines::store::{LocalEdit, StoredRoutines, SyncDevice};

use super::super::Event;
use super::super::services::Services;
use systemprompt_ui_sections::scheduled::{ScheduledProblem, Ticket};

// Why: the next-run times are drawn to the minute, so the page is read
// again at least once a minute even when nothing in the store changed.
const MINUTE: Duration = Duration::from_secs(60);

/// What the Scheduled destination asks the routines extension to do.
#[derive(Debug, Clone)]
pub enum ScheduledEffect {
    Read,
    // Why: wakes the page on a store change or the next minute.
    Watch,
    Edit {
        ticket: Ticket,
        edit: Box<LocalEdit>,
    },
    Sync,
    Launch {
        id: RoutineId,
        launch: Box<FarmLaunch>,
    },
    // Why: a local routine's run, begun now by the runner on this device.
    RunHere {
        id: RoutineId,
    },
    Credentials,
    SaveCredential(CredentialSave),
    Revoke(String),
}

// Why: the store's and the farm's failures as the section names them.
pub(super) const fn handle_problem(error: &RoutinesHandleError) -> ScheduledProblem {
    match error {
        RoutinesHandleError::Withheld => ScheduledProblem::Unreachable,
        RoutinesHandleError::Detached | RoutinesHandleError::NoEngine => ScheduledProblem::Detached,
        RoutinesHandleError::NoQuestion
        | RoutinesHandleError::Store(RoutinesError::UnknownRoutine { .. }) => {
            ScheduledProblem::Gone
        },
        RoutinesHandleError::Store(_)
        | RoutinesHandleError::Settings(_)
        | RoutinesHandleError::Encode(_) => ScheduledProblem::Store,
    }
}

const fn farm_problem(_: &FarmError) -> ScheduledProblem {
    ScheduledProblem::Cloud
}

const fn save_problem(error: &CredentialSaveError) -> ScheduledProblem {
    match error {
        CredentialSaveError::Reserved => ScheduledProblem::Reserved,
        CredentialSaveError::Invalid(_) => ScheduledProblem::Invalid,
        CredentialSaveError::OtherKind => ScheduledProblem::OtherKind,
        CredentialSaveError::Taken => ScheduledProblem::Taken,
        CredentialSaveError::Rejected => ScheduledProblem::Rejected,
        CredentialSaveError::Link
        | CredentialSaveError::Unreachable(_)
        | CredentialSaveError::Failed(_)
        | CredentialSaveError::Farm(_) => ScheduledProblem::Cloud,
    }
}

/// What the routines extension answered.
#[derive(Debug, Clone)]
pub enum ScheduledEvent {
    Read(Box<StoredRoutines>),
    Ticked,
    Edited {
        ticket: Ticket,
        result: Result<(), ScheduledProblem>,
    },
    // Why: `Ok(true)` when the pass ran but the instance did not answer.
    Synced(Result<bool, ScheduledProblem>),
    Launched {
        id: RoutineId,
        result: Result<(), ScheduledProblem>,
    },
    Credentials(Result<Vec<RoutineCredential>, ScheduledProblem>),
    CredentialSaved(Result<(), ScheduledProblem>),
    Revoked(Result<(), ScheduledProblem>),
}

fn device(accounts: &Accounts) -> Option<SyncDevice> {
    let id = DeviceId::try_new(accounts.install_id().into_inner()).ok()?;
    Some(SyncDevice {
        id,
        name: accounts.device_name().to_owned(),
    })
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

async fn watch(handle: &RoutinesHandle) -> ScheduledEvent {
    let mut changes = handle.changes();
    tokio::select! {
        _ = changes.changed() => {},
        () = tokio::time::sleep(MINUTE) => {},
    }
    ScheduledEvent::Ticked
}

async fn sync(handle: &RoutinesHandle, accounts: &Accounts) -> ScheduledEvent {
    let Some(device) = device(accounts) else {
        return ScheduledEvent::Synced(Err(ScheduledProblem::Detached));
    };
    let result = match handle.sync(device, now_ms()).await {
        Ok(report) => Ok(report.offline),
        Err(RoutinesHandleError::Withheld) => Ok(true),
        Err(error) => Err(handle_problem(&error)),
    };
    ScheduledEvent::Synced(result)
}

async fn save_credential(handle: &RoutinesHandle, save: &CredentialSave) -> ScheduledEvent {
    let farm = match handle.farm() {
        Ok(farm) => farm,
        Err(error) => return ScheduledEvent::CredentialSaved(Err(handle_problem(&error))),
    };
    // Why: the upload link is the farm's own; DynWork never follows a redirect.
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build();
    let Ok(http) = http else {
        return ScheduledEvent::CredentialSaved(Err(ScheduledProblem::Cloud));
    };
    let result = farm.save_credential(&http, save).await;
    ScheduledEvent::CredentialSaved(result.map_err(|e| save_problem(&e)))
}

async fn launch(handle: &RoutinesHandle, id: RoutineId, request: &FarmLaunch) -> ScheduledEvent {
    let result = match handle.farm() {
        Ok(farm) => farm
            .launch(request)
            .await
            .map(|_| ())
            .map_err(|e| farm_problem(&e)),
        Err(error) => Err(handle_problem(&error)),
    };
    ScheduledEvent::Launched { id, result }
}

async fn credentials(handle: &RoutinesHandle) -> ScheduledEvent {
    let result = match handle.farm() {
        Ok(farm) => farm.list_credentials().await.map_err(|e| farm_problem(&e)),
        Err(error) => Err(handle_problem(&error)),
    };
    ScheduledEvent::Credentials(result)
}

async fn revoke(handle: &RoutinesHandle, name: &str) -> ScheduledEvent {
    let result = match handle.farm() {
        Ok(farm) => farm
            .delete_credential(name)
            .await
            .map_err(|e| save_problem(&e)),
        Err(error) => Err(handle_problem(&error)),
    };
    ScheduledEvent::Revoked(result)
}

// Why: the services' routines handle and accounts, cloned for the task.
pub fn run_on(
    services: &Services,
    effect: ScheduledEffect,
) -> impl Future<Output = Event> + Send + 'static {
    run(services.routines.clone(), services.accounts.clone(), effect)
}

pub async fn run(handle: RoutinesHandle, accounts: Accounts, effect: ScheduledEffect) -> Event {
    let heard = match effect {
        ScheduledEffect::Read => ScheduledEvent::Read(Box::new(handle.routines().await)),
        ScheduledEffect::Watch => watch(&handle).await,
        ScheduledEffect::Edit { ticket, edit } => {
            let result = handle.edit(*edit, now_ms()).await;
            ScheduledEvent::Edited {
                ticket,
                result: result.map_err(|e| handle_problem(&e)),
            }
        },
        ScheduledEffect::Sync => sync(&handle, &accounts).await,
        ScheduledEffect::Launch {
            id,
            launch: request,
        } => launch(&handle, id, &request).await,
        ScheduledEffect::RunHere { id } => {
            let result = handle.run_now(&id, now_ms()).await;
            ScheduledEvent::Launched {
                id,
                result: result.map(|_| ()).map_err(|e| handle_problem(&e)),
            }
        },
        ScheduledEffect::Credentials => credentials(&handle).await,
        ScheduledEffect::SaveCredential(save) => save_credential(&handle, &save).await,
        ScheduledEffect::Revoke(name) => revoke(&handle, &name).await,
    };
    Event::Scheduled(heard)
}
