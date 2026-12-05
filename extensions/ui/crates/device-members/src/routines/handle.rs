//! The handle the routines member provides: the desk, the store,
//! the settings and the instance's clients.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use systemprompt::device::protocol::ids::AccountId;
use systemprompt::harness::extension::{ExtensionSettings, SettingsError};
use systemprompt::routines::RoutinesError;
use systemprompt::routines::clock::{DueRun, tick};
use systemprompt::routines::model::{DeviceId, RoutineId, SyncAccountId};
use systemprompt::routines::proposals::ProposalDesk;
use systemprompt::routines::settings::TaskSettings;
use systemprompt::routines::store::{
    FileStorage, LocalEdit, RoutineStorage, StoredRoutines, SyncDevice, SyncPass, SyncReport,
    apply_edit, sync_pass,
};
use tokio::sync::{Mutex, broadcast, watch};

use super::execution::ExecutionState;
use super::run_engine::RunEngine;
use crate::routines::chats::CloudChats;
use crate::routines::farm::FarmClient;

const DUE: usize = 32;

/// Why a routines call did not go through.
#[derive(Debug, thiserror::Error)]
pub enum RoutinesHandleError {
    #[error("no applied instance reaches routines")]
    Withheld,
    #[error("the routines store is not attached yet")]
    Detached,
    #[error(transparent)]
    Store(#[from] RoutinesError),
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error("a sync request could not be encoded")]
    Encode(#[from] serde_json::Error),
    #[error("no engine runs this device's routines yet")]
    NoEngine,
    #[error("the run has no open question")]
    NoQuestion,
}

/// The applied instance's routines clients, for one account.
#[derive(Debug, Clone)]
pub struct RoutinesTarget {
    pub account: AccountId,
    pub farm: FarmClient,
    pub chats: CloudChats,
    pub sync: systemprompt::routines::store::GovernedSync,
}

/// Routines as the shell and the clock reach them. Cheap to clone; every clone
/// shares one store.
#[derive(Clone)]
pub struct RoutinesHandle {
    shared: Arc<Shared>,
}

struct Shared {
    desk: ProposalDesk,
    storage: OnceLock<FileStorage>,
    settings: OnceLock<ExtensionSettings>,
    store: Mutex<StoredRoutines>,
    target: watch::Sender<Option<RoutinesTarget>>,
    changed: watch::Sender<u64>,
    due: broadcast::Sender<DueRun>,
    engine: watch::Sender<Option<Arc<dyn RunEngine>>>,
    instance: AtomicU64,
    execution: ExecutionState,
}

impl Default for RoutinesHandle {
    fn default() -> Self {
        Self {
            shared: Arc::new(Shared {
                desk: ProposalDesk::new(),
                storage: OnceLock::new(),
                settings: OnceLock::new(),
                store: Mutex::new(StoredRoutines::default()),
                target: watch::channel(None).0,
                changed: watch::channel(0).0,
                due: broadcast::channel(DUE).0,
                engine: watch::channel(None).0,
                instance: AtomicU64::new(0),
                execution: ExecutionState::default(),
            }),
        }
    }
}

impl RoutinesHandle {
    pub fn desk(&self) -> &ProposalDesk {
        &self.shared.desk
    }

    pub fn target(&self) -> Result<RoutinesTarget, RoutinesHandleError> {
        self.shared
            .target
            .borrow()
            .clone()
            .ok_or(RoutinesHandleError::Withheld)
    }

    pub fn farm(&self) -> Result<FarmClient, RoutinesHandleError> {
        self.target().map(|target| target.farm)
    }

    pub fn chats(&self) -> Result<CloudChats, RoutinesHandleError> {
        self.target().map(|target| target.chats)
    }

    pub fn changes(&self) -> watch::Receiver<u64> {
        self.shared.changed.subscribe()
    }

    pub fn due_runs(&self) -> broadcast::Receiver<DueRun> {
        self.shared.due.subscribe()
    }

    pub fn attach_engine(&self, engine: Arc<dyn RunEngine>) {
        self.shared.engine.send_replace(Some(engine));
    }

    pub(crate) fn execution(&self) -> &ExecutionState {
        &self.shared.execution
    }

    pub(crate) fn engines(&self) -> watch::Receiver<Option<Arc<dyn RunEngine>>> {
        self.shared.engine.subscribe()
    }

    pub(crate) fn engine(&self) -> Result<Arc<dyn RunEngine>, RoutinesHandleError> {
        self.shared
            .engine
            .borrow()
            .clone()
            .ok_or(RoutinesHandleError::NoEngine)
    }

    pub(crate) async fn update<T>(
        &self,
        change: impl FnOnce(&mut StoredRoutines) -> Result<T, RoutinesError>,
    ) -> Result<T, RoutinesHandleError> {
        let mut store = self.shared.store.lock().await;
        let made = change(&mut store)?;
        self.save(&store)?;
        drop(store);
        Ok(made)
    }

    pub async fn routines(&self) -> StoredRoutines {
        self.shared.store.lock().await.clone()
    }

    pub async fn edit(&self, edit: LocalEdit, now: i64) -> Result<(), RoutinesHandleError> {
        let account = self.sync_account()?;
        let mut store = self.shared.store.lock().await;
        apply_edit(&mut store, edit, now, account)?;
        self.save(&store)
    }

    pub fn task_settings(&self) -> Result<TaskSettings, RoutinesHandleError> {
        let settings = self
            .shared
            .settings
            .get()
            .ok_or(RoutinesHandleError::Detached)?;
        Ok(settings.get()?)
    }

    pub fn set_task_settings(&self, value: TaskSettings) -> Result<(), RoutinesHandleError> {
        let settings = self
            .shared
            .settings
            .get()
            .ok_or(RoutinesHandleError::Detached)?;
        Ok(settings.set(&value)?)
    }

    pub async fn tick(
        &self,
        device: &DeviceId,
        now: i64,
    ) -> Result<Vec<DueRun>, RoutinesHandleError> {
        let mut store = self.shared.store.lock().await;
        let going: Vec<RoutineId> = store
            .runs
            .iter()
            .filter(|run| !run.state.finished())
            .map(|run| run.routine.clone())
            .collect();
        let started = tick(&mut store, device, now, |routine| going.contains(routine))?;
        if !started.is_empty() {
            self.save(&store)?;
            drop(store);
            for run in &started {
                self.announce(run);
            }
        }
        Ok(started)
    }

    pub async fn sync(
        &self,
        device: SyncDevice,
        now: i64,
    ) -> Result<SyncReport, RoutinesHandleError> {
        let target = self.target()?;
        let account = SyncAccountId::try_new(target.account.as_str())?;
        let mut store = self.shared.store.lock().await;
        let mut pass = SyncPass {
            state: &mut store,
            account,
            device,
            now,
        };
        let report = sync_pass(&mut pass, &target.sync).await?;
        self.save(&store)?;
        drop(store);
        Ok(report)
    }

    pub(crate) fn announce(&self, run: &DueRun) {
        // Why: discard-ok: no runner listening means the run waits in the store as
        // running, and the next start settles it.
        let _sent = self.shared.due.send(run.clone());
    }

    pub(crate) fn attach(&self, storage: FileStorage, settings: ExtensionSettings) {
        // Why: discard-ok: a second attach keeps the first, the files are the same.
        let _settings = self.shared.settings.set(settings);
        let loaded = storage.load();
        if self.shared.storage.set(storage).is_err() {
            return;
        }
        match loaded {
            Ok(state) => {
                if let Ok(mut store) = self.shared.store.try_lock() {
                    *store = state;
                }
            },
            Err(error) => tracing::warn!(error = %error, "the routines store could not be read"),
        }
    }

    // Why: moves on each time the applied instance changes or goes, so a
    // client built for the last one is built again.
    pub fn instance(&self) -> u64 {
        self.shared.instance.load(Ordering::Acquire)
    }

    pub(crate) fn follow(&self, target: RoutinesTarget) {
        self.shared.target.send_replace(Some(target));
        self.shared.instance.fetch_add(1, Ordering::AcqRel);
    }

    pub(crate) fn withhold(&self) {
        self.shared
            .target
            .send_if_modified(|current| current.take().is_some());
        self.shared.instance.fetch_add(1, Ordering::AcqRel);
    }

    fn sync_account(&self) -> Result<Option<SyncAccountId>, RoutinesHandleError> {
        self.shared
            .target
            .borrow()
            .as_ref()
            .map(|target| SyncAccountId::try_new(target.account.as_str()))
            .transpose()
            .map_err(RoutinesHandleError::from)
    }

    fn save(&self, store: &StoredRoutines) -> Result<(), RoutinesHandleError> {
        let storage = self
            .shared
            .storage
            .get()
            .ok_or(RoutinesHandleError::Detached)?;
        storage.save(store)?;
        self.shared.changed.send_modify(|count| *count += 1);
        Ok(())
    }
}

impl fmt::Debug for RoutinesHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RoutinesHandle")
            .field("withheld", &self.shared.target.borrow().is_none())
            .finish_non_exhaustive()
    }
}
